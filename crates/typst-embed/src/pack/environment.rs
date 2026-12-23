use super::error::ProjectPackError;
use super::fonts::supply_candidates;
use super::requirements::verify_external_package_requirements;
use super::{ExternalFontRequirement, ProjectPack};
use crate::{FontSet, PackageBundle, PackageBundleSet, RenderDate, RenderEnvironment};
use std::collections::HashMap;
use typst::foundations::{Dict, IntoValue};
use typst_pack::Digest;

/// Builds a render environment whose document resources are exactly those
/// declared by a [`ProjectPack`].
#[derive(Clone, Debug)]
pub struct ProjectPackEnvironmentBuilder<'a> {
    pack: &'a ProjectPack,
    package_bundles: Vec<PackageBundle>,
    font_files: HashMap<Digest, Vec<u8>>,
    render_date: RenderDate,
    inputs: Dict,
}

impl<'a> ProjectPackEnvironmentBuilder<'a> {
    pub(super) fn new(pack: &'a ProjectPack) -> Self {
        Self {
            pack,
            package_bundles: Vec::new(),
            font_files: HashMap::new(),
            render_date: RenderDate::default(),
            inputs: Dict::new(),
        }
    }

    /// Copy only Render Context from an existing environment.
    pub fn render_context_from(mut self, environment: &RenderEnvironment) -> Self {
        self.render_date = environment.render_date();
        self.inputs = environment.inputs().clone();
        self
    }

    /// Use an explicit Render Date.
    pub fn render_date(mut self, render_date: RenderDate) -> Self {
        self.render_date = render_date;
        self
    }

    /// Replace the Typst values visible through `sys.inputs`.
    pub fn inputs(mut self, inputs: Dict) -> Self {
        self.inputs = inputs;
        self
    }

    /// Add or replace one Typst value visible through `sys.inputs`.
    pub fn input(mut self, key: impl Into<String>, value: impl IntoValue) -> Self {
        self.inputs.insert(key.into().into(), value.into_value());
        self
    }

    /// Use an existing environment to fulfill declared external resources.
    /// Undeclared packages and fonts are ignored.
    pub fn fulfill_from(mut self, environment: &RenderEnvironment) -> Self {
        for requirement in &self.pack.external_package_requirements {
            if let Some(bundle) = environment.package_bundle(requirement.spec()) {
                self = self.package_bundle(bundle.clone());
            }
        }
        let mut needed = self.pack.external_font_digests();
        needed.retain(|digest| !self.font_files.contains_key(digest));
        supply_candidates(&mut self.font_files, needed, environment.font_set());
        self
    }

    /// Supply an exact external Package Bundle.
    pub fn package_bundle(mut self, bundle: PackageBundle) -> Self {
        if let Some(existing) = self
            .package_bundles
            .iter_mut()
            .find(|existing| existing.spec() == bundle.spec())
        {
            *existing = bundle;
        } else {
            self.package_bundles.push(bundle);
        }
        self
    }

    /// Supply exact external Package Bundles.
    pub fn package_bundles(mut self, bundles: impl IntoIterator<Item = PackageBundle>) -> Self {
        for bundle in bundles {
            self = self.package_bundle(bundle);
        }
        self
    }

    /// Supply an exact external font container.
    pub fn font_file(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        let data = bytes.into();
        self.font_files.insert(Digest::of(&data), data);
        self
    }

    /// Supply exact external font containers.
    pub fn font_files(mut self, files: impl IntoIterator<Item = impl Into<Vec<u8>>>) -> Self {
        for file in files {
            self = self.font_file(file);
        }
        self
    }

    /// Build the exact render environment. Checks packages first, then
    /// fails on the first missing font. For an editable subset and all
    /// missing fonts, use [`ProjectPack::resolve_fonts`].
    pub fn build(self) -> Result<RenderEnvironment, ProjectPackError> {
        if let Some(bundle) = self.package_bundles.iter().find(|bundle| {
            !self
                .pack
                .external_package_requirements
                .iter()
                .any(|requirement| requirement.spec() == bundle.spec())
        }) {
            return Err(ProjectPackError::UnexpectedExternalPackage {
                spec: bundle.spec().clone(),
            });
        }

        let supplied_packages =
            PackageBundleSet::from_bundles(self.package_bundles).map_err(|duplicate| {
                ProjectPackError::DuplicatePackage {
                    spec: duplicate.spec,
                }
            })?;
        verify_external_package_requirements(&self.pack.external_package_requirements, |spec| {
            supplied_packages.get(spec)
        })?;

        let mut supplied = self.font_files;
        let font_files = self
            .pack
            .as_pack()
            .font_requirements()
            .iter()
            .map(|font| self.pack.font_bytes(font, &mut supplied))
            .collect::<Result<Vec<_>, _>>()
            .map_err(ExternalFontRequirement::missing)?;

        RenderEnvironment::builder()
            .package_bundles(
                self.pack
                    .package_bundles
                    .bundles()
                    .iter()
                    .cloned()
                    .chain(supplied_packages.bundles().iter().cloned()),
            )
            .font_set(FontSet::from_font_files(font_files))
            .render_date(self.render_date)
            .inputs(self.inputs)
            .build()
            .map_err(ProjectPackError::Environment)
    }
}
