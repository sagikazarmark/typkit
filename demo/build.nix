{
  config,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  # Include the parent workspace for path dependencies, but never local
  # build output, node_modules or Cloudflare state.
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../crates
      ../LICENSE-APACHE
      ../LICENSE-MIT
      ./Cargo.toml
      ./Cargo.lock
      ./Dioxus.toml
      ./package.json
      ./src
      ./worker/Cargo.toml
      ./worker/src
    ];
  };
  modules = pkgs.importNpmLock.buildNodeModules {
    npmRoot = ./.;
    inherit (pkgs) nodejs;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  frontend =
    fullstack:
    config.dioxus.platform.buildDioxusBundle (
      inputs.dioxus.lib.projectArgs {
        inherit src fullstack;
        root = ./.;
        cargoRoot = "demo";
        env.CC_wasm32_unknown_unknown = config.env.CC_wasm32_unknown_unknown;
        preBuild = ''
          (
            cd demo
            ln -s ${modules}/node_modules node_modules
            node_modules/.bin/tailwindcss -i src/style.css -o build/style.css --minify
            mkdir -p public/fonts
            while IFS= read -r font || [[ -n "$font" ]]; do
              cp "$cargoDeps"/typst-assets-*/files/fonts/"$font" public/fonts/
            done < ../crates/diotypst/src/fonts.txt
          )
        '';
      }
    );
  inherit (config.workers) platform;
  worker = platform.buildWorker (
    inputs.workers.lib.projectArgs {
      inherit src;
      root = ./worker;
      workspace = ./.;
      cargoRoot = "demo";
      buildAndTestSubdir = "demo/worker";
    }
  );
in
{
  outputs.demo = {
    fullstack = frontend true;
    cloudflare = platform.buildWorkerDeployment {
      pname = "diotypst-demo";
      inherit (worker) version;
      bundles.worker = platform.buildWorkerBundle { inherit worker; };
      files.public = "${frontend false}/public";
    };
  };
}
