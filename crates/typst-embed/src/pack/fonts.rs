use super::{ExternalFontRequirement, ProjectPack, ProjectPackError};
use crate::FontSet;
use std::collections::{HashMap, HashSet};
use typst::text::FontInfo;
use typst_pack::Digest;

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
        let mut seen = HashSet::new();
        let mut supplied = HashMap::new();
        let mut additions = Vec::new();
        let mut needed = self.external_font_digests();
        for data in project_files {
            let digest = Digest::of(data);
            if !seen.insert(digest) || self.pack.font_data(&digest).is_some() {
                continue;
            }
            if FontInfo::iter(data).next().is_none() {
                return Err(ProjectPackError::UnrecognizedFont);
            }
            if needed.remove(&digest) {
                supplied.insert(digest, data.to_vec());
            } else {
                additions.push(data);
            }
        }

        supply_candidates(&mut supplied, needed, candidates);
        let mut files = Vec::new();
        let mut missing = Vec::new();
        for result in self.ordered_fonts(supplied, |digest| seen.contains(digest)) {
            match result {
                Ok(data) => files.push(data),
                Err(pin) => missing.push(pin),
            }
        }
        files.extend(additions.into_iter().map(<[u8]>::to_vec));
        Ok((FontSet::from_font_files(files), missing))
    }

    pub(super) fn external_font_digests(&self) -> HashSet<Digest> {
        self.pack
            .font_requirements()
            .iter()
            .filter(|font| !font.embedded)
            .map(|font| font.digest)
            .collect()
    }

    // Both paths use the validated embedded bytes and the original mixed
    // order. Only editing can omit an embedded container.
    pub(super) fn ordered_fonts(
        &self,
        mut supplied: HashMap<Digest, Vec<u8>>,
        keep_embedded: impl Fn(&Digest) -> bool,
    ) -> impl Iterator<Item = Result<Vec<u8>, ExternalFontRequirement>> {
        self.pack
            .font_requirements()
            .iter()
            .filter_map(move |font| {
                if let Some(data) = self.pack.font_data(&font.digest) {
                    return keep_embedded(&font.digest).then(|| Ok(data.to_vec()));
                }
                Some(
                    supplied
                        .remove(&font.digest)
                        .ok_or_else(|| ExternalFontRequirement::from_pack(font)),
                )
            })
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
