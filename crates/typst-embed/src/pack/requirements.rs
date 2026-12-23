use super::{ProjectPackError, archive_error};
use crate::{PackageBundle, PackageSpec};
use typst_pack::PackIssue;
use typst_pack::package::{Catalog, Tree};

/// An exact Complete Package Tree that must be fulfilled outside a Project Pack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalPackageRequirement {
    spec: PackageSpec,
    tree_digest: [u8; 32],
}

impl ExternalPackageRequirement {
    pub(super) fn new(spec: PackageSpec, tree_digest: [u8; 32]) -> Self {
        Self { spec, tree_digest }
    }

    /// Return the exact package spec.
    pub fn spec(&self) -> &PackageSpec {
        &self.spec
    }

    /// Return the SHA-256 package tree digest, as defined by the `.typk`
    /// format.
    pub fn tree_digest(&self) -> [u8; 32] {
        self.tree_digest
    }

    pub(super) fn verify_bundle(&self, bundle: &PackageBundle) -> Result<(), ProjectPackError> {
        let tree = self.verify_tree(bundle)?;
        // An imported digest alone cannot establish that the package declares
        // the right identity. Reuse pack's declaration check when one is present.
        if tree.file("typst.toml").is_some() {
            Catalog::new()
                .insert(self.spec.clone(), tree, false)
                .map_err(|error| archive_error(&error))?;
        }
        Ok(())
    }

    fn verify_tree(&self, bundle: &PackageBundle) -> Result<Tree, ProjectPackError> {
        if bundle.files().next().is_none() {
            return Err(ProjectPackError::EmptyExternalPackage {
                spec: self.spec.clone(),
            });
        }
        let tree = Tree::new(bundle.files()).map_err(|error| {
            archive_error(&PackIssue::InvalidPackage {
                spec: self.spec.clone(),
                issues: error.issues,
            })
        })?;
        if tree.digest().as_bytes() != &self.tree_digest {
            return Err(ProjectPackError::MismatchedExternalPackage {
                spec: self.spec.clone(),
            });
        }
        Ok(tree)
    }
}

/// An exact font container that must be fulfilled outside a Project Pack.
///
/// The whole container is required: every face it holds is available to the
/// document once it is supplied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalFontRequirement {
    container_digest: [u8; 32],
    families: Vec<String>,
    face_indices: Vec<u32>,
}

impl ExternalFontRequirement {
    pub(super) fn from_pack(requirement: &typst_pack::font::Requirement) -> Self {
        let mut families = Vec::new();
        for face in &requirement.faces {
            if !families.contains(&face.family) {
                families.push(face.family.clone());
            }
        }
        Self {
            container_digest: *requirement.digest.as_bytes(),
            families,
            face_indices: requirement.faces.iter().map(|face| face.index).collect(),
        }
    }

    /// Return the SHA-256 digest of the exact container bytes.
    pub fn container_digest(&self) -> [u8; 32] {
        self.container_digest
    }

    /// Return the distinct families listed in the manifest, in face order.
    /// These hints can be absent or inaccurate; match the container digest.
    pub fn families(&self) -> &[String] {
        &self.families
    }

    /// Return the informational face indices listed in the manifest.
    /// Their count does not determine the number of readable faces.
    pub fn face_indices(&self) -> &[u32] {
        &self.face_indices
    }

    pub(super) fn missing(self) -> ProjectPackError {
        ProjectPackError::MissingExternalFont {
            container_digest: self.container_digest,
            families: self.families,
        }
    }
}

pub(super) fn verify_package(
    requirements: &[ExternalPackageRequirement],
    bundle: &PackageBundle,
) -> Result<(), ProjectPackError> {
    let Some(expected) = requirements.iter().find(|r| r.spec() == bundle.spec()) else {
        return Ok(());
    };
    expected.verify_bundle(bundle)
}

pub(super) fn verify_external_package_requirements<'a>(
    requirements: &[ExternalPackageRequirement],
    mut get: impl FnMut(&PackageSpec) -> Option<&'a PackageBundle>,
) -> Result<(), ProjectPackError> {
    for expected in requirements {
        let bundle =
            get(&expected.spec).ok_or_else(|| ProjectPackError::MissingExternalPackage {
                spec: expected.spec.clone(),
            })?;
        expected.verify_tree(bundle)?;
    }
    Ok(())
}
