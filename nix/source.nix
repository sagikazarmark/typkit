{ lib, files }:
lib.fileset.toSource {
  root = ../.;
  fileset = lib.fileset.unions (
    [
      ../Cargo.toml
      ../Cargo.lock
      ../crates/diotypst/Cargo.toml
      ../crates/diotypst/src/lib.rs
      ../crates/typst-embed/Cargo.toml
      ../crates/typst-embed/src/lib.rs
      ../crates/typst-embed/examples
      ../crates/typst-pack/Cargo.toml
      ../crates/typst-pack/README.md
      ../crates/typst-pack/build.rs
      ../crates/typst-pack/docs
      ../crates/typst-pack/embedded-typst.toml
      ../crates/typst-pack/src
      ../crates/typst-pack-cli/Cargo.toml
      ../crates/typst-package-source/Cargo.toml
      ../crates/typst-package-source/src/lib.rs
      ../crates/typst-session/Cargo.toml
      ../crates/typst-session/src/lib.rs
    ]
    ++ files
  );
}
