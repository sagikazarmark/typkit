{
  inputs,
  lib,
  pkgs,
  ...
}:

let
  inherit ((lib.importTOML ../Cargo.toml).workspace.package) version;
  platform = inputs.portable-rust.lib.makePortableRustPlatform {
    inherit pkgs;
    rustToolchain = (inputs.rust-overlay.lib.mkRustBin { } pkgs).stable.latest.minimal;
  };
  targets = with platform.targets; [
    aarch64-darwin
    aarch64-linux-glibc
    x86_64-linux-glibc
    x86_64-linux-musl
    x86_64-windows-msvc
  ];
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      ../LICENSE-APACHE
      ../LICENSE-MIT
    ];
  };

  release =
    target:
    let
      cli = platform.buildRustPackage {
        pname = "typst-pack-cli";
        bin = "typst-pack";
        inherit version target src;
        cargoLock.lockFile = ../Cargo.lock;
        env.CARGO_PROFILE_RELEASE_LTO = "thin";
        # The CLI also imports COM routines from combase.dll. An override
        # replaces portable-rust's list, so name all required system DLLs.
        allowedLibraries =
          if target.os == "windows" then
            [
              "advapi32.dll"
              "api-ms-win-core-synch-l1-2-0.dll"
              "bcrypt.dll"
              "bcryptprimitives.dll"
              "combase.dll"
              "kernel32.dll"
              "ntdll.dll"
              "shell32.dll"
              "ws2_32.dll"
            ]
          else
            null;
      };
      extraFiles = {
        LICENSE-APACHE = ../LICENSE-APACHE;
        LICENSE-MIT = ../LICENSE-MIT;
        "README.md" = ../crates/typst-pack-cli/README.md;
      };
      zip = "typst-pack-cli-${target.rustTarget}.zip";
    in
    pkgs.mkReleaseArtifacts (
      {
        inherit version;
        name = "typst-pack-cli-${target.rustTarget}";
        checksums = "individual";
      }
      // (
        if target.os == "windows" then
          {
            # Use the same flat layout in a native Windows archive.
            artifacts.${zip} = pkgs.runCommand zip { nativeBuildInputs = [ pkgs.zip ]; } ''
              mkdir stage
              cd stage
              cp ${cli}/bin/typst-pack.exe .
              ${lib.concatMapAttrsStringSep "\n" (name: path: "cp ${path} ${name}") extraFiles}
              touch -t 198001010000 *
              zip -X -q "$out" *
            '';
          }
        else
          {
            binaries.${target.rustTarget} = cli;
            archive = { inherit extraFiles; };
          }
      )
    );
in
{
  outputs.release = builtins.listToAttrs (
    map (target: lib.nameValuePair target.rustTarget (release target)) targets
  );
}
