//! The embedded Typst pinning policy. Typst crates share internal types, so
//! every upstream Typst crate must resolve to the one release declared
//! in `embedded-typst.toml`. This runs in the repository only; downstream
//! builds of the published crate never read workspace files, and the
//! workspace checks skip themselves outside the repository.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The workspace root, or `None` outside the repository (for example when
/// testing the published package).
fn workspace_root() -> Option<&'static Path> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !dir.ends_with("crates/typst-pack") {
        return None;
    }
    let root = dir.parent()?.parent()?;
    root.join("Cargo.toml").is_file().then_some(root)
}

fn read_toml(path: &Path) -> toml::Value {
    let source = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    toml::from_str(&source)
        .unwrap_or_else(|error| panic!("failed to parse {}: {error}", path.display()))
}

// Follow the workspace's crates/* layout, plus the two unpublished workspaces.
// Their package names, including typst-pack-fuzz, are not upstream Typst pins.
fn manifests(root: &Path) -> BTreeMap<String, PathBuf> {
    let crates = std::fs::read_dir(root.join("crates")).unwrap();
    crates
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .chain([
            root.join("demo"),
            root.join("demo/worker"),
            root.join("fuzz"),
        ])
        .map(|dir| {
            let path = dir.join("Cargo.toml");
            let name = read_toml(&path)["package"]["name"]
                .as_str()
                .unwrap()
                .to_owned();
            (name, path)
        })
        .collect()
}

fn is_upstream(name: &str, local: &BTreeMap<String, PathBuf>) -> bool {
    (name == "typst" || name.starts_with("typst-")) && !local.contains_key(name)
}

fn baseline() -> toml::Value {
    toml::from_str(include_str!("../embedded-typst.toml")).unwrap()
}

fn engine_version(baseline: &toml::Value) -> &str {
    baseline["typst"]["version"].as_str().unwrap()
}

fn dependencies(manifest: &toml::Value) -> impl Iterator<Item = (&String, &toml::Value)> {
    let targets = manifest.get("target").and_then(toml::Value::as_table);
    std::iter::once(manifest)
        .chain(manifest.get("workspace"))
        .chain(targets.into_iter().flat_map(|table| table.values()))
        .flat_map(|section| {
            ["dependencies", "dev-dependencies", "build-dependencies"]
                .into_iter()
                .filter_map(|kind| section.get(kind)?.as_table())
        })
        .flatten()
}

#[test]
fn every_direct_typst_dependency_is_pinned_exactly() {
    let baseline = baseline();
    let expected = format!("={}", engine_version(&baseline));
    let Some(root) = workspace_root() else {
        return;
    };
    let local = manifests(root);
    let workspace = root.join("Cargo.toml");
    for path in local.values().chain([&workspace]) {
        let manifest = read_toml(path);
        for (alias, spec) in dependencies(&manifest) {
            // Inherited requirements are checked at [workspace.dependencies].
            let name = spec
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(alias);
            if is_upstream(name, &local) && spec.get("workspace").is_none() {
                let pin = spec.as_str().or_else(|| spec.get("version")?.as_str());
                assert_eq!(pin, Some(expected.as_str()), "{}: {name}", path.display());
            }
        }
    }
}

#[test]
fn the_lockfile_resolves_each_typst_crate_once_at_the_embedded_release() {
    let baseline = baseline();
    let expected = engine_version(&baseline);
    let Some(root) = workspace_root() else {
        return;
    };
    let local = manifests(root);
    for file in ["Cargo.lock", "demo/Cargo.lock", "fuzz/Cargo.lock"] {
        let path = root.join(file);
        // cargo-fuzz generates this ignored lockfile on first use.
        if file == "fuzz/Cargo.lock" && !path.exists() {
            continue;
        }
        let lockfile = read_toml(&path);
        let mut seen = BTreeMap::<&str, Vec<&str>>::new();
        for package in lockfile["package"].as_array().unwrap() {
            let name = package["name"].as_str().unwrap();
            if is_upstream(name, &local) {
                seen.entry(name)
                    .or_default()
                    .push(package["version"].as_str().unwrap());
            }
        }
        assert!(
            seen.contains_key("typst"),
            "{file} does not resolve `typst`"
        );
        for (name, versions) in seen {
            assert_eq!(versions, [expected], "{file}: {name}");
        }
    }
}

#[test]
fn the_demo_fonts_match_the_embedded_release() {
    let Some(root) = workspace_root() else {
        return;
    };
    let recipes = std::fs::read_to_string(root.join("demo/justfile")).unwrap();
    let tag = recipes.lines().find_map(|line| {
        let (key, value) = line.split_once(":=")?;
        (key.trim() == "typst_assets_version").then(|| value.trim().trim_matches('"'))
    });
    assert_eq!(tag, Some(engine_version(&baseline())));
}

#[test]
fn the_official_cli_oracle_matches_the_embedded_release() {
    let baseline = baseline();
    assert_eq!(
        baseline["official-cli"]["version"].as_str(),
        Some(engine_version(&baseline))
    );
}

#[test]
fn the_reported_version_names_the_embedded_release() {
    let baseline = baseline();
    assert_eq!(typst_pack::TYPST_VERSION, engine_version(&baseline));
    assert!(
        typst_pack::VERSION.ends_with(&format!("(Typst {})", engine_version(&baseline))),
        "{}",
        typst_pack::VERSION
    );
}
