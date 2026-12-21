use super::{ExternalFontRequirement, ProjectPack, ProjectPackError};
use crate::{FontSet, PackageBundle};
use std::collections::HashMap;
use typst_pack::package::Tree;

impl ProjectPack {
    /// Save dependency edits while retaining every external requirement.
    ///
    /// Pass the complete desired embedded packages plus available external
    /// bundles, one per exact spec. A matching external spec is checked even
    /// on a no-op; every other bundle is embedded. Omitting an embedded
    /// package removes it. Pass the same complete project font list and
    /// separate candidates as for [`Self::resolve_fonts`].
    ///
    /// Fulfillment alone preserves the original bytes. File and metadata
    /// edits can still be saved with missing dependencies. Changing embedded
    /// resources requires exact bytes for **all** external requirements and
    /// fails if rebuilding would change a retained font's face descriptors.
    /// Edit a clone to keep the original for retry. To remove or change
    /// external requirements, use [`Self::replace_dependencies`] instead.
    pub fn reconcile_dependencies<'a>(
        self,
        packages: &[PackageBundle],
        project_files: impl IntoIterator<Item = &'a [u8]>,
        candidates: &FontSet,
    ) -> Result<Self, ProjectPackError> {
        let mut embedded = HashMap::new();
        for bundle in packages {
            if embedded.insert(bundle.spec(), bundle).is_some() {
                return Err(ProjectPackError::DuplicatePackage {
                    spec: bundle.spec().clone(),
                });
            }
        }

        let mut missing = None;
        for pin in self.external_package_requirements() {
            if let Some(bundle) = embedded.remove(pin.spec()) {
                pin.verify_bundle(bundle)?;
            } else {
                missing.get_or_insert(pin.spec());
            }
        }

        let fonts = self.project_fonts(project_files)?;
        if fonts.additions.is_empty()
            && fonts.retained.len() == self.pack.font_requirements().len()
            && embedded.len() == self.package_bundles().len()
            && self.pack.packages().all(|(spec, tree)| {
                embedded
                    .get(spec)
                    .is_some_and(|bundle| same_tree(bundle, tree))
            })
        {
            return Ok(self);
        }

        if let Some(spec) = missing {
            return Err(ProjectPackError::MissingExternalPackage { spec: spec.clone() });
        }
        let mut builder = self.replace_dependencies();
        for bundle in packages {
            if !embedded.contains_key(bundle.spec()) {
                builder = builder.external_package_bundle(bundle.clone());
                continue;
            }
            // The file-based builder cannot represent an empty bundle.
            if bundle.files().next().is_none() {
                return Err(ProjectPackError::EmptyEmbeddedPackage {
                    spec: bundle.spec().clone(),
                });
            }
            builder = builder.package_bundle(bundle.clone());
        }

        let mut supplied = fonts.fulfill(candidates);
        for font in &fonts.retained {
            let data = self
                .font_bytes(font, &mut supplied)
                .map_err(ExternalFontRequirement::missing)?;
            builder = if font.embedded {
                builder.font_file(data)
            } else {
                builder.external_font_file(data)
            };
        }
        for data in fonts.additions {
            builder = builder.font_file(data);
        }
        let rebuilt = builder.build()?;
        // A foreign manifest's informational faces need not match what the
        // builder derives from the exact same container.
        for (index, font) in fonts.retained.into_iter().enumerate() {
            if rebuilt.pack.font_requirements().get(index) != Some(font) {
                return Err(ProjectPackError::ChangedFontRequirement {
                    digest: font.digest,
                });
            }
        }
        Ok(rebuilt)
    }
}

// Bundle equality includes file order. Compare unique paths against the
// validated tree without copying or hashing the files again.
fn same_tree(bundle: &PackageBundle, tree: &Tree) -> bool {
    bundle.files().count() == tree.files().count()
        && bundle
            .files()
            .all(|(path, data)| tree.file(path) == Some(data))
}
