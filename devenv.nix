{
  config,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  # Cross toolchain for type-checking the cfg(windows) code paths.
  mingw = pkgs.pkgsCross.mingwW64.stdenv.cc;
  inherit (inputs.typkit.packages.${pkgs.stdenv.hostPlatform.system}) typst-pack;
  portableRustPlatform = inputs.portable-rust.lib.makePortableRustPlatform {
    inherit pkgs;
    rustToolchain = config.languages.rust.toolchainPackage.override { extensions = [ ]; };
  };
  releaseTargets = with inputs.portable-rust.lib.targets; [
    aarch64-darwin
    aarch64-linux-glibc
    x86_64-linux-glibc
    x86_64-linux-musl
    x86_64-windows-msvc
  ];
in
{
  imports = [ ./demo/_devenv.nix ];

  cachix.pull = [ "sagikazarmark-ci" ];
  dotenv.enable = true;

  # `cargo check --target x86_64-pc-windows-gnu` type-checks the cfg(windows)
  # code without a Windows runner. psm assembles per-architecture sources and
  # stacker compiles windows.c, so both need a Windows-targeting C toolchain
  # even though checking never links. The crate gates no code on target_env,
  # so this reaches the same source the MSVC release build compiles.
  #
  # The toolchain is referenced by path rather than listed in `packages`: its
  # setup hook would export CC/AR for every target and break host builds.
  env.CC_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-gcc";
  env.AR_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-ar";

  packages = with pkgs; [
    just
    jq
    git
    curl
    gnutar
    gzip
    xz

    # Native system-downloader support.
    pkg-config
    openssl

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
    lld.enable = true;
  };

  outputs.release = inputs.extras.lib.mkReleaseArtifacts pkgs {
    inherit (typst-pack) version;
    name = typst-pack.pname;
    binaries = lib.genAttrs' releaseTargets (target: {
      name = target.rustTarget;
      value = typst-pack.override {
        rustPlatform = portableRustPlatform;
        inherit target;
      };
    });
    archive.extraFiles = {
      LICENSE-APACHE = ./LICENSE-APACHE;
      LICENSE-MIT = ./LICENSE-MIT;
      "README.md" = ./crates/typst-pack-cli/README.md;
    };
  };
}
