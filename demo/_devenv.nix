{
  config,
  inputs,
  pkgs,
  ...
}:

let
  cwd = "${config.git.root}/demo";
  port = toString config.processes."demo:serve".ports.http.value;
in
{
  imports = [
    ./build.nix
    "${inputs.extras}/modules/integrations/browsers.nix"
    inputs.dioxus.devenvModules.default
    inputs.workers.devenvModules.default
  ];

  env = {
    # arborium builds C sources for the browser target.
    CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${port}";
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  };

  browsers.playwright = {
    enable = true;
    packageLock = ./package-lock.json;
    browsers = [
      "chromium"
      "chromium-headless-shell"
      "ffmpeg"
    ];
  };

  # The root workspace has its own wasm-bindgen resolution.
  dioxus = {
    enable = true;
    web.enable = true;
    lockFile = ./Cargo.lock;
  };
  workers = {
    enable = true;
    lockFile = ./Cargo.lock;
  };

  languages.javascript = {
    enable = true;
    npm.enable = true;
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
}
