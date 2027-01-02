{
  lib,
  importNpmLock,
  nodejs,
  llvmPackages,
  projectArgs,
  buildDioxusBundle,
  workerProjectArgs,
  workerPlatform,
}:

let
  # Include the parent workspace for path dependencies, but never local
  # build output, node_modules or Cloudflare state.
  src = import ../nix/source.nix {
    inherit lib;
    files = [
      ../crates/diotypst/src
      ../crates/diotypst/README.md
      ../crates/typst-embed/src
      ../crates/typst-embed/README.md
      ../crates/typst-package-source/src
      ../crates/typst-package-source/README.md
      ../crates/typst-session/src
      ../crates/typst-session/README.md
      ./Cargo.toml
      ./Cargo.lock
      ./Dioxus.toml
      ./package.json
      ./index.html
      ./src
      ./worker/Cargo.toml
      ./worker/src
    ];
  };
  modules = importNpmLock.buildNodeModules {
    npmRoot = ./.;
    inherit nodejs;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  frontend =
    fullstack:
    buildDioxusBundle (
      projectArgs {
        inherit src fullstack;
        root = ./.;
        cargoRoot = "demo";
        env.CC_wasm32_unknown_unknown = "${llvmPackages.clang-unwrapped}/bin/clang";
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
        postInstall = ''
          diff -r demo/public/fonts "$out/public/fonts"
        '';
      }
    );
  worker = workerPlatform.buildWorker (
    workerProjectArgs {
      inherit src;
      root = ./worker;
      workspace = ./.;
      cargoRoot = "demo";
      buildAndTestSubdir = "demo/worker";
    }
  );
in
{
  fullstack = frontend true;
  web = workerPlatform.buildWorkerDeployment {
    pname = "diotypst-demo";
    inherit (worker) version;
    bundles.worker = workerPlatform.buildWorkerBundle { inherit worker; };
    files.public = "${frontend false}/public";
  };
}
