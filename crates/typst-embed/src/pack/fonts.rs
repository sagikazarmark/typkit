use super::{ExternalFontRequirement, ProjectPack, ProjectPackError};
use crate::FontSet;
use std::collections::{HashMap, HashSet};
use typst::text::FontInfo;
use typst_pack::{Digest, font::Requirement};

// Classify project uploads before consulting the host. An unchanged save
// needs neither the missing containers nor a scan of the candidate set.
pub(super) struct ProjectFonts<'pack, 'a> {
    pub retained: Vec<&'pack Requirement>,
    pub additions: Vec<&'a [u8]>,
    uploads: HashMap<Digest, &'a [u8]>,
}

impl ProjectFonts<'_, '_> {
    pub fn fulfill(&self, candidates: &FontSet) -> HashMap<Digest, Vec<u8>> {
        let mut supplied = HashMap::new();
        let mut needed = HashSet::new();
        for font in self.retained.iter().filter(|font| !font.embedded) {
            if let Some(data) = self.uploads.get(&font.digest) {
                supplied.insert(font.digest, data.to_vec());
            } else {
                needed.insert(font.digest);
            }
        }
        supply_candidates(&mut supplied, needed, candidates);
        supplied
    }
}

impl ProjectPack {
    /// Resolve available fonts for editing, independently of packages.
    ///
    /// Pass the **complete current** project font list, initially
    /// [`Self::font_files`]. Omitting an embedded file removes it from the
    /// result. External requirements remain in force: only exact project or
    /// candidate bytes fulfill them. The result follows pack order, then
    /// appends distinct new project files in first-seen order. A project
    /// file without a readable face yields [`ProjectPackError::UnrecognizedFont`].
    ///
    /// The second value lists **all** missing external containers in pack
    /// order. A partial set can support preview. Before reusing a layout,
    /// require no missing fonts and compare its actual environment's font
    /// set with the result for the current inputs. Check incoming packages
    /// with [`Self::verify_package`], or use [`Self::render_environment_from`]
    /// for strict fulfillment of the original pack.
    pub fn resolve_fonts<'a>(
        &self,
        project_files: impl IntoIterator<Item = &'a [u8]>,
        candidates: &FontSet,
    ) -> Result<(FontSet, Vec<ExternalFontRequirement>), ProjectPackError> {
        let fonts = self.project_fonts(project_files)?;
        let mut supplied = fonts.fulfill(candidates);
        let mut files = Vec::new();
        let mut missing = Vec::new();
        for font in fonts.retained {
            match self.font_bytes(font, &mut supplied) {
                Ok(data) => files.push(data),
                Err(pin) => missing.push(pin),
            }
        }
        files.extend(fonts.additions.into_iter().map(<[u8]>::to_vec));
        Ok((FontSet::from_font_files(files), missing))
    }

    pub(super) fn project_fonts<'a>(
        &self,
        project_files: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<ProjectFonts<'_, 'a>, ProjectPackError> {
        let mut uploads = HashMap::new();
        let mut additions = Vec::new();
        let external = self.external_font_digests();
        for data in project_files {
            let digest = Digest::of(data);
            if uploads.insert(digest, data).is_some() || self.pack.font_data(&digest).is_some() {
                continue;
            }
            if FontInfo::iter(data).next().is_none() {
                return Err(ProjectPackError::UnrecognizedFont);
            }
            if !external.contains(&digest) {
                additions.push(data);
            }
        }
        let retained = self
            .pack
            .font_requirements()
            .iter()
            .filter(|font| !font.embedded || uploads.contains_key(&font.digest))
            .collect();
        Ok(ProjectFonts {
            retained,
            additions,
            uploads,
        })
    }

    pub(super) fn external_font_digests(&self) -> HashSet<Digest> {
        self.pack
            .font_requirements()
            .iter()
            .filter(|font| !font.embedded)
            .map(|font| font.digest)
            .collect()
    }

    pub(super) fn font_bytes(
        &self,
        font: &Requirement,
        supplied: &mut HashMap<Digest, Vec<u8>>,
    ) -> Result<Vec<u8>, ExternalFontRequirement> {
        self.pack
            .font_data(&font.digest)
            .map(<[u8]>::to_vec)
            .or_else(|| supplied.remove(&font.digest))
            .ok_or_else(|| ExternalFontRequirement::from_pack(font))
    }
}

pub(super) fn supply_candidates(
    supplied: &mut HashMap<Digest, Vec<u8>>,
    mut needed: HashSet<Digest>,
    candidates: &FontSet,
) {
    if needed.is_empty() {
        return;
    }
    for data in candidates.container_files() {
        let digest = Digest::of(&data);
        if needed.remove(&digest) {
            supplied.insert(digest, data.to_vec());
            if needed.is_empty() {
                break;
            }
        }
    }
}
