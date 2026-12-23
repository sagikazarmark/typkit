use super::{FontSet, Project, ProjectPack, ProjectPackError, RenderEnvironment, cetz_bundle};
use std::io::{Cursor, Write};
use typst::World;
use typst_pack::Digest;
use zip::{ZipWriter, write::SimpleFileOptions};

#[test]
fn missing_packages_do_not_mask_missing_fonts_or_block_recovery() {
    let stock = typst_assets::fonts().next().unwrap();
    // Same family, style and weight, but three distinct containers.
    let first = [stock, &[0]].concat();
    let last = [stock, &[1]].concat();
    let package = cetz_bundle(b"exact");
    let pack = ProjectPack::builder(Project::from_source("Draft"))
        .external_package_bundle(package.clone())
        .external_font_file(first.as_slice())
        .font_file(stock)
        .external_font_file(last.as_slice())
        .build()
        .unwrap();
    let pins = pack.external_font_requirements();
    let host = RenderEnvironment::builder()
        .font_set(FontSet::from_font_files([stock]))
        .build()
        .unwrap();
    let (partial, missing) = pack.resolve_fonts([stock], host.font_set()).unwrap();
    assert_eq!(partial, pack.font_set());
    assert_eq!(missing, pins);
    assert_eq!(missing[0].families(), missing[1].families());
    assert_eq!(
        missing[0].container_digest(),
        *Digest::of(&first).as_bytes()
    );
    assert_eq!(missing[1].container_digest(), *Digest::of(&last).as_bytes());

    assert!(matches!(
        pack.render_environment_from(&host),
        Err(ProjectPackError::MissingExternalPackage { .. })
    ));
    let wrong = cetz_bundle(b"wrong");
    let mismatch = pack.verify_package(&wrong).unwrap_err();
    assert!(matches!(
        mismatch,
        ProjectPackError::MismatchedExternalPackage { .. }
    ));
    assert_eq!(
        pack.environment_builder()
            .package_bundle(wrong)
            .build()
            .unwrap_err(),
        mismatch
    );
    assert_eq!(
        pack.render_environment_with_external_packages([package.clone()])
            .unwrap_err(),
        ProjectPackError::MissingExternalFont {
            container_digest: pins[0].container_digest(),
            families: pins[0].families().to_vec(),
        }
    );

    let candidates = FontSet::from_font_files([stock, &last, &last]);
    let (partial, missing) = pack.resolve_fonts([stock], &candidates).unwrap();
    assert_eq!(partial, FontSet::from_font_files([stock, &last]));
    assert_eq!(missing, &pins[..1]);
    let (complete, missing) = pack.resolve_fonts([stock, &first], &candidates).unwrap();
    assert!(missing.is_empty());
    assert_eq!(
        complete,
        FontSet::from_font_files([first.as_slice(), stock, &last])
    );
    let strict = pack
        .environment_builder()
        .package_bundle(package)
        .font_files([last.as_slice(), &first])
        .build()
        .unwrap();
    assert_eq!(strict.font_set(), &complete);
}

#[test]
fn project_membership_controls_removals_and_only_new_uploads_append() {
    let mut fonts = typst_assets::fonts();
    let [a, b, c, d, e, f, ambient] = std::array::from_fn(|_| fonts.next().unwrap());
    let pack = ProjectPack::builder(Project::from_source("Draft"))
        .font_file(a)
        .external_font_file(b)
        .font_file(c)
        .external_font_file(d)
        .build()
        .unwrap();
    let candidates = FontSet::from_font_files([ambient, d, a, b, e, c]);
    let (set, missing) = pack
        .resolve_fonts([f, c, b, e, f, c, b], &candidates)
        .unwrap();
    assert!(missing.is_empty());
    assert_eq!(set, FontSet::from_font_files([b, c, d, f, e]));

    let (set, missing) = pack.resolve_fonts([c, a], &candidates).unwrap();
    assert!(missing.is_empty());
    assert_eq!(set, FontSet::from_font_files([a, b, c, d]));
    assert_eq!(
        pack.resolve_fonts([c, b"not a font"], &candidates),
        Err(ProjectPackError::UnrecognizedFont)
    );
}

// Build a TTC from real faces. Table offsets in each sfnt are relative
// to the start of the collection, not the start of the face.
fn collection(faces: &[&[u8]]) -> Vec<u8> {
    let mut data = b"ttcf\0\x01\0\0".to_vec();
    data.extend_from_slice(&(faces.len() as u32).to_be_bytes());
    data.resize(12 + faces.len() * 4, 0);
    for (i, face) in faces.iter().enumerate() {
        let base = data.len().next_multiple_of(4);
        data.resize(base, 0);
        data[12 + i * 4..16 + i * 4].copy_from_slice(&(base as u32).to_be_bytes());
        data.extend_from_slice(face);
        let tables = u16::from_be_bytes([face[4], face[5]]) as usize;
        let (records, _) = data[base + 12..].as_chunks_mut::<16>();
        for table in &mut records[..tables] {
            let offset = u32::from_be_bytes(table[8..12].try_into().unwrap());
            table[8..12].copy_from_slice(&(offset + base as u32).to_be_bytes());
        }
    }
    data
}

#[test]
fn collection_slots_keep_original_indices_after_an_unreadable_face() {
    let mut fonts = typst_assets::fonts();
    let a = fonts.next().unwrap();
    let b = fonts.next().unwrap();
    let mut data = collection(&[a, b, a]);
    data[12..16].copy_from_slice(&u32::MAX.to_be_bytes());
    let pack = ProjectPack::builder(Project::from_source("Draft"))
        .external_font_file(data.as_slice())
        .build()
        .unwrap();
    assert_eq!(pack.external_font_requirements()[0].face_indices(), [1, 2]);
    let candidates = FontSet::empty().with_fallback_font_files([data.clone()]);
    let (set, missing) = pack.resolve_fonts([], &candidates).unwrap();
    assert!(missing.is_empty());
    assert_eq!(set, FontSet::from_font_files([data]));
    let store = set.font_store();
    for (slot, index) in [(0, 1), (1, 2)] {
        let face = store.font(slot).unwrap();
        assert_eq!(face.index(), index);
        assert_eq!(store.book().info(slot), Some(face.info()));
    }
    assert!(store.font(2).is_none());
}

// A foreign producer can omit or misdescribe faces on external pins.
fn foreign_pack(first: &[u8], second: &[u8]) -> ProjectPack {
    let manifest = format!(
        r#"
format-version = 2
entrypoint = "main.typ"
[[files]]
path = "main.typ"
digest = "{}"
[[fonts]]
digest = "{}"
embedded = false
[[fonts]]
digest = "{}"
embedded = false
faces = [{{ family = "Other", index = 77 }}]
"#,
        Digest::of(b"Draft"),
        Digest::of(first),
        Digest::of(second)
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("typst-pack.toml", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    zip.start_file("project/main.typ", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"Draft").unwrap();
    ProjectPack::from_bytes(zip.finish().unwrap().into_inner()).unwrap()
}

#[test]
fn foreign_face_lists_survive_file_edits_but_block_a_lossy_rebuild() {
    let mut fonts = typst_assets::fonts();
    let [first, second] = std::array::from_fn(|_| fonts.next().unwrap());
    let pack = foreign_pack(first, second);
    let bytes = pack.to_bytes().unwrap();
    let host = FontSet::from_font_files([first, second]);
    assert_eq!(
        pack.clone()
            .reconcile_dependencies(&[cetz_bundle(b"")], [], &host),
        Err(ProjectPackError::ChangedFontRequirement {
            digest: Digest::of(first)
        })
    );
    let unchanged = pack
        .clone()
        .reconcile_dependencies(&[], [second], &host)
        .unwrap();
    assert_eq!(unchanged.to_bytes().unwrap(), bytes);
    let edited = unchanged
        .with_project(Project::from_source("Edited"))
        .unwrap()
        .reconcile_dependencies(&[], [], &FontSet::empty())
        .unwrap();
    let raw = super::decode_pack(&edited.to_bytes().unwrap());
    assert_eq!(raw.font_requirements(), pack.as_pack().font_requirements());
}

#[test]
fn manifest_face_lists_are_neither_match_filters_nor_slot_counts() {
    let mut fonts = typst_assets::fonts();
    let a = fonts.next().unwrap();
    let b = fonts.next().unwrap();
    let both = collection(&[a, b]);
    let pack = foreign_pack(&both, a);
    let (_, missing) = pack.resolve_fonts([], &FontSet::empty()).unwrap();
    assert!(missing[0].face_indices().is_empty());
    assert_eq!(missing[1].families(), ["Other"]);
    assert_eq!(missing[1].face_indices(), [77]);
    let host = RenderEnvironment::builder()
        .font_set(FontSet::from_font_files([a, &both]))
        .build()
        .unwrap();
    let (expected, missing) = pack.resolve_fonts([], host.font_set()).unwrap();
    assert!(missing.is_empty());
    let env = pack.render_environment_from(&host).unwrap();
    assert_eq!(env.font_set(), &expected);
    let world = env.world(pack.project().clone()).unwrap();
    assert_eq!(world.font(0).unwrap().data().as_slice(), both);
    assert_eq!(world.font(1).unwrap().index(), 1);
    assert_eq!(world.font(2).unwrap().data().as_slice(), a);
    assert!(world.font(3).is_none());
}

#[test]
fn layout_reuse_needs_current_complete_inputs_and_the_actual_ordered_set() {
    let mut fonts = typst_assets::fonts();
    let [a, b, extra] = std::array::from_fn(|_| fonts.next().unwrap());
    let pack = ProjectPack::builder(Project::from_source("Draft"))
        .external_font_file(a)
        .font_file(b)
        .build()
        .unwrap();
    let host = FontSet::empty();
    let (expected, missing) = pack.resolve_fonts([a, b], &host).unwrap();
    assert!(missing.is_empty());
    let env = RenderEnvironment::builder()
        .font_set(expected.clone())
        .build()
        .unwrap();
    let mut world = env.world(pack.project().clone()).unwrap();
    crate::compile_paged(&world).unwrap();
    assert_eq!(world.environment().font_set(), &expected);

    // The model can change before the worker sees an environment update.
    let (current, missing) = pack.resolve_fonts([b], &host).unwrap();
    assert!(!missing.is_empty());
    assert_ne!(world.environment().font_set(), &current);
    for replacement in [
        FontSet::from_font_files([b, a]),
        FontSet::from_font_files([a, b, extra]),
        expected.clone().with_fallback_font_files([extra]),
    ] {
        world.replace_environment(env.to_builder().font_set(replacement).build().unwrap());
        crate::compile_paged(&world).unwrap();
        assert_ne!(world.environment().font_set(), &expected);
    }
}
