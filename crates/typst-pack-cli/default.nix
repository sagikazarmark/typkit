{
  lib,
  rustPlatform,
  stdenv,
  target ? null,
  version,
}:

rustPlatform.buildRustPackage (
  {
    inherit version;
    pname = "typst-pack-cli";
    src = import ../../nix/source.nix {
      inherit lib;
      files = [ ./src ./tests ];
    };
    cargoLock.lockFile = ../../Cargo.lock;
    buildAndTestSubdir = "crates/typst-pack-cli";
    env.CARGO_PROFILE_RELEASE_LTO = "thin";
    meta.mainProgram = "typst-pack";
  }
  // lib.optionalAttrs (target != null) {
    inherit target;
    bin = "typst-pack";
    # The CLI also imports COM routines from combase.dll.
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
    # Cargo fingerprints the vendor path, which varies per build on Darwin.
    cacheDependencies = stdenv.buildPlatform.isLinux;
  }
)
