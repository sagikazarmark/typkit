{ pkgs, ... }:

let
  # Cross toolchain for type-checking the cfg(windows) code paths.
  mingw = pkgs.pkgsCross.mingwW64.stdenv.cc;
in
{
  # `cargo check --target x86_64-pc-windows-gnu` type-checks the cfg(windows)
  # code without a Windows runner. psm assembles per-architecture sources and
  # stacker compiles windows.c, so both need a Windows-targeting C toolchain
  # even though checking never links. The crate gates no code on target_env,
  # so this reaches the same source the msvc release build compiles.
  #
  # The toolchain is referenced by path rather than listed in `packages`: its
  # setup hook would export CC/AR for every target and break host builds.
  env.CC_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-gcc";
  env.AR_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-ar";
  # arborium builds C sources for the demo's browser target.
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  packages = with pkgs; [
    just
    jq
    git
    curl
    gnutar
    gzip
    xz

    lld
    # Native system-downloader support.
    pkg-config
    openssl

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  # Match dx, wasm-bindgen, wasm-opt and worker-build to the demo, not the
  # publishable workspace (which has its own wasm-bindgen resolution).
  dioxus = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };
  worker-build = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };
  wrangler.enable = true;

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" "x86_64-pc-windows-gnu" ];

      # At the version dist-workspace.toml pins (devenv-extras).
      dist.enable = true;
    };

    javascript = {
      enable = true;
      npm.enable = true;
    };
  };
}
