{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    nixpkgs-multiverse.url = "github:fzakaria/nixpkgs-multiverse";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    portable-rust = {
      url = "github:sagikazarmark/portable-rust.nix/v0.3.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
    };
    dioxus = {
      url = "github:sagikazarmark/dioxus.nix/v0.1.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
      inputs.portable-rust.follows = "portable-rust";
    };
    workers = {
      url = "github:sagikazarmark/workers.nix/v0.2.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.dioxus.follows = "dioxus";
    };
  };

  nixConfig = {
    extra-substituters = [ "https://sagikazarmark.cachix.org" ];
    extra-trusted-public-keys = [
      "sagikazarmark.cachix.org-1:1glSvkErhHaIMS4TwsiBJEmRT7Agk4IECVhzdvn8Ltg="
    ];
  };

  outputs =
    {
      nixpkgs,
      nixpkgs-multiverse,
      rust-overlay,
      dioxus,
      workers,
      ...
    }:
    let
      inherit (nixpkgs) lib;
      inherit ((lib.importTOML ./Cargo.toml).workspace.package) version;

      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];

      forEachSystem = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      mkTypstPack = pkgs: pkgs.callPackage ./crates/typst-pack-cli { inherit version; };
    in
    {
      overlays.default = final: _prev: {
        typst-pack = mkTypstPack final;
      };

      packages = forEachSystem (
        pkgs:
        let
          toolchain = (rust-overlay.lib.mkRustBin { } pkgs).fromRustupToolchainFile ./rust-toolchain.toml;
          tools = {
            inherit pkgs;
            multiverse = nixpkgs-multiverse.multiverse.${pkgs.stdenv.hostPlatform.system}.versions;
            rustToolchain = toolchain.override { extensions = [ ]; };
            lockFile = ./demo/Cargo.lock;
          };
          demo = pkgs.callPackage ./demo {
            inherit (dioxus.lib) projectArgs;
            inherit (dioxus.lib.platformFromCargoLock tools) buildDioxusBundle;
            workerProjectArgs = workers.lib.projectArgs;
            workerPlatform = workers.lib.platformFromCargoLock tools;
          };
        in
        rec {
          default = typst-pack;
          typst-pack = mkTypstPack pkgs;
          inherit (demo) web fullstack;
        }
      );
    };
}
