use super::{
    FontSet, GOLDEN_PACK, PackageBundle, Project, ProjectPack, ProjectPackError,
    ProjectPackMetadata, cetz_bundle, decode_pack, package_manifest,
};
use typst_pack::Digest;

fn bundle(spec: &str, data: &str) -> PackageBundle {
    PackageBundle::builder(spec.parse().unwrap())
        .file("lib.typ", data)
        .build()
        .unwrap()
}

#[test]
fn fulfillment_and_reordered_package_files_preserve_foreign_bytes() {
    let original = ProjectPack::from_bytes(GOLDEN_PACK).unwrap();
    assert_ne!(typst_pack::archive::encode(original.as_pack()), GOLDEN_PACK);
    let badge = &original.package_bundles()[0];
    let mut reversed = PackageBundle::builder(badge.spec().clone());
    for (path, data) in badge.files().collect::<Vec<_>>().into_iter().rev() {
        reversed = reversed.file(path, data);
    }
    let reversed = reversed.build().unwrap();
    assert_ne!(&reversed, badge);
    let exact = typst_assets::fonts().next().unwrap();
    let unchanged = original
        .clone()
        .with_project(original.project().clone())
        .unwrap()
        .with_metadata(original.metadata().cloned())
        .reconcile_dependencies(&[reversed], [exact, exact], &FontSet::empty())
        .unwrap();
    assert_eq!(unchanged.to_bytes().unwrap(), GOLDEN_PACK);

    let fulfilled = unchanged
        .reconcile_dependencies(
            &[cetz_bundle(b""), badge.clone()],
            [exact],
            &FontSet::empty(),
        )
        .unwrap();
    assert_eq!(fulfilled.to_bytes().unwrap(), GOLDEN_PACK);
}

#[test]
fn metadata_and_source_edits_save_without_discovery_or_fulfillment() {
    let original = ProjectPack::from_bytes(GOLDEN_PACK).unwrap();
    let metadata = original
        .metadata()
        .unwrap()
        .clone()
        .with_name("Book")
        .with_author("李");
    let renamed = original
        .clone()
        .with_metadata(Some(metadata.clone()))
        .reconcile_dependencies(original.package_bundles(), [], &FontSet::empty())
        .unwrap();
    let raw = decode_pack(&renamed.to_bytes().unwrap());
    assert_eq!(raw.identity(), original.as_pack().identity());
    assert_eq!(raw.metadata().unwrap().authors, ["diotypst", "李"]);

    let mut project = renamed.project().clone();
    project
        .set_file("doc/report", "#import \"@local/new:1.0.0\"")
        .unwrap();
    project.set_main("doc/report").unwrap();
    let edited = renamed
        .with_project(project)
        .unwrap()
        .reconcile_dependencies(original.package_bundles(), [], &FontSet::empty())
        .unwrap();
    let raw = decode_pack(&edited.to_bytes().unwrap());
    let before = original.as_pack();
    assert_ne!(raw.identity(), before.identity());
    assert_eq!(raw.entrypoint(), "doc/report");
    assert_eq!(raw.file("assets/logo.png"), before.file("assets/logo.png"));
    assert_eq!(raw.package_requirements(), before.package_requirements());
    assert!(raw.packages().eq(before.packages()));
    assert_eq!(raw.font_requirements(), before.font_requirements());
    assert_eq!(edited.metadata(), Some(&metadata));
}

#[test]
fn replacement_needs_every_exact_pin_and_can_be_retried() {
    let original = ProjectPack::from_bytes(GOLDEN_PACK).unwrap();
    let badge = original.package_bundles()[0].clone();
    let changed = bundle("@demo/badge:0.1.0", "changed");
    let pin = cetz_bundle(b"");
    let exact = typst_assets::fonts().next().unwrap();
    let wrong = [exact, &[0]].concat();
    let host = FontSet::from_font_files([wrong.as_slice()]);
    let save = |packages: &[PackageBundle], fonts: &[&[u8]]| {
        original
            .clone()
            .reconcile_dependencies(packages, fonts.iter().copied(), &host)
    };
    for packages in [&[][..], std::slice::from_ref(&changed)] {
        assert_eq!(
            save(packages, &[]),
            Err(ProjectPackError::MissingExternalPackage {
                spec: pin.spec().clone(),
            })
        );
    }
    for embedded in [&badge, &changed] {
        assert_eq!(
            save(&[embedded.clone(), cetz_bundle(b"wrong")], &[exact]),
            Err(ProjectPackError::MismatchedExternalPackage {
                spec: pin.spec().clone()
            })
        );
    }
    let packages = [changed.clone(), pin];
    for uploads in [&[][..], &[wrong.as_slice()]] {
        assert_eq!(
            save(&packages, uploads),
            Err(ProjectPackError::MissingExternalFont {
                container_digest: *Digest::of(exact).as_bytes(),
                families: vec!["Libertinus Serif".into()],
            })
        );
    }
    assert_eq!(original.to_bytes().unwrap(), GOLDEN_PACK);
    let saved = save(&packages, &[exact]).unwrap();
    let reopened = ProjectPack::from_bytes(saved.to_bytes().unwrap()).unwrap();
    assert_eq!(reopened.package_bundles(), &[changed]);
    assert_eq!(
        reopened.external_package_requirements(),
        original.external_package_requirements()
    );
    assert_eq!(
        reopened.as_pack().font_requirements(),
        original.as_pack().font_requirements()
    );
    assert_eq!(reopened.metadata(), original.metadata());
}

#[test]
fn exact_specs_distinguish_additions_from_pins_and_omissions_remove_packages() {
    let original = ProjectPack::from_bytes(GOLDEN_PACK).unwrap();
    let local = bundle("@local/cetz:0.4.2", "local");
    let newer = bundle("@preview/cetz:0.4.3", "newer");
    let host = FontSet::from_font_files(typst_assets::fonts());
    let saved = original
        .clone()
        .reconcile_dependencies(&[newer.clone(), cetz_bundle(b""), local.clone()], [], &host)
        .unwrap();
    let reopened = ProjectPack::from_bytes(saved.to_bytes().unwrap()).unwrap();
    assert_eq!(reopened.package_bundles(), &[local, newer]);
    assert_eq!(
        reopened.external_package_requirements(),
        original.external_package_requirements()
    );
    assert!(reopened.font_files().is_empty());
    assert_eq!(
        reopened.as_pack().font_requirements(),
        original.as_pack().font_requirements()
    );
}

#[test]
fn font_edits_keep_surviving_order_and_append_only_distinct_project_files() {
    let mut fonts = typst_assets::fonts();
    let [a, b, c, d, e, f, ambient] = std::array::from_fn(|_| fonts.next().unwrap());
    let bytes = ProjectPack::builder(Project::from_source("Draft"))
        .font_file(a)
        .external_font_file(b)
        .font_file(c)
        .external_font_file(d)
        .metadata(ProjectPackMetadata::new().with_author("A").with_author("B"))
        .build()
        .unwrap()
        .to_bytes()
        .unwrap();
    let original = ProjectPack::from_bytes(&bytes).unwrap();
    let unchanged = original
        .clone()
        .reconcile_dependencies(&[], [c, a, c, b], &FontSet::empty())
        .unwrap();
    assert!(unchanged.to_bytes().unwrap() == bytes);
    for files in [&[c][..], &[a, c, e]] {
        assert!(matches!(
            original
                .clone()
                .reconcile_dependencies(&[], files.iter().copied(), &FontSet::empty()),
            Err(ProjectPackError::MissingExternalFont { .. })
        ));
    }
    let host = FontSet::from_font_files([ambient, d, a]);
    let files = [f, c, b, e, f, b, c];
    let saved = original
        .clone()
        .reconcile_dependencies(&[], files, &host)
        .unwrap();
    let raw = decode_pack(&saved.to_bytes().unwrap());
    let requirements = raw.font_requirements();
    assert_eq!(
        &requirements[..3],
        &original.as_pack().font_requirements()[1..]
    );
    assert_eq!(requirements.len(), 5);
    assert!(requirements[3..].iter().all(|font| font.embedded));
    assert_eq!(raw.font_data(&requirements[3].digest), Some(f));
    assert_eq!(raw.font_data(&requirements[4].digest), Some(e));
    assert_eq!(raw.metadata().unwrap().authors, ["A", "B"]);
    let (preview, missing) = original.resolve_fonts(files, &host).unwrap();
    assert!(missing.is_empty());
    let env = saved
        .environment_builder()
        .font_files([b, d])
        .build()
        .unwrap();
    assert_eq!(env.font_set(), &preview);
}

#[test]
fn conflicting_or_invalid_inputs_never_merge_or_disappear() {
    let original = ProjectPack::from_bytes(GOLDEN_PACK).unwrap();
    let badge = &original.package_bundles()[0];
    let pin = cetz_bundle(b"");
    for duplicate in [badge, &pin] {
        let packages = [badge.clone(), pin.clone(), duplicate.clone()];
        assert_eq!(
            original
                .clone()
                .reconcile_dependencies(&packages, [], &FontSet::empty()),
            Err(ProjectPackError::DuplicatePackage {
                spec: duplicate.spec().clone()
            })
        );
    }
    let exact = typst_assets::fonts().next().unwrap();
    let empty = PackageBundle::builder(badge.spec().clone())
        .build()
        .unwrap();
    assert_eq!(
        original
            .clone()
            .reconcile_dependencies(&[empty, pin.clone()], [exact], &FontSet::empty()),
        Err(ProjectPackError::EmptyEmbeddedPackage {
            spec: badge.spec().clone()
        })
    );
    let invalid = PackageBundle::builder(badge.spec().clone())
        .file("typst.toml", package_manifest("other", "0.1.0"))
        .build()
        .unwrap();
    let result =
        original
            .clone()
            .reconcile_dependencies(&[invalid, pin], [exact], &FontSet::empty());
    assert!(
        matches!(result, Err(ProjectPackError::Archive { message }) if message.contains("other"))
    );
    assert_eq!(
        original.clone().reconcile_dependencies(
            original.package_bundles(),
            [b"bad".as_slice()],
            &FontSet::empty()
        ),
        Err(ProjectPackError::UnrecognizedFont)
    );
    assert_eq!(original.to_bytes().unwrap(), GOLDEN_PACK);
}
