{
  config,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  cwd = "${config.git.root}/demo";
  port = toString config.processes."demo:serve".ports.http.value;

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
  cachix.pull = [ "sagikazarmark-ci" ];
  dotenv.enable = true;

  env = {
    # `cargo check --target x86_64-pc-windows-gnu` type-checks the cfg(windows)
    # code without a Windows runner. psm assembles per-architecture sources and
    # stacker compiles windows.c, so both need a Windows-targeting C toolchain
    # even though checking never links. The crate gates no code on target_env,
    # so this reaches the same source the MSVC release build compiles.
    #
    # The toolchain is referenced by path rather than listed in `packages`: its
    # setup hook would export CC/AR for every target and break host builds.
    CC_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-gcc";
    AR_x86_64_pc_windows_gnu = "${mingw}/bin/x86_64-w64-mingw32-ar";

    # arborium builds C sources for the browser target.
    CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${port}";
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
    WEBKIT_EGL_VENDOR = if pkgs.stdenv.isLinux then
      "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json" else "";
  };

  packages = with pkgs; [
    just
    actionlint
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

  browsers = {
    lightpanda = {
      enable = true;
      serve.enable = true;
      serve.protocols = [ "cdp" ];
    };

    playwright = {
      enable = true;
      packageLock = ./demo/package-lock.json;
      browsers = [
        "chromium"
        "chromium-headless-shell"
        "firefox"
        "webkit"
        "ffmpeg"
      ];
    };
  };

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
    lld.enable = true;
  };

  languages.javascript = {
    enable = true;
    npm.enable = true;
  };

  # The root workspace has its own wasm-bindgen resolution.
  dioxus = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };

  worker-build = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };

  tasks."demo:assets" = {
    inherit cwd;
    description = "Build the stylesheet and fetch the pinned Typst fonts";
    exec = "just build-assets";
  };

  processes."demo:assets" = {
    inherit cwd;
    after = [ "demo:assets" ];
    exec = "just watch-assets";
  };

  processes."demo:serve" = {
    inherit cwd;
    after = [ "devenv:processes:demo:assets@started" ];
    ports.http.allocate = 8080;
    exec = "just serve --port ${port}";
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
