import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "diotypst-demo",
    compatibilityDate: "2026-07-14",
    entrypoint: "dist/worker/index.js",
    previewUrls: true,
    observability: { enabled: true },
    domains: ["typst-demo.dioxus.cc"],
    env: {
      ASSETS: bindings.assets(),
    },
    assets: {
      notFoundHandling: "single-page-application",
      runWorkerFirst: ["/typst/*"],
    },
  },
});
