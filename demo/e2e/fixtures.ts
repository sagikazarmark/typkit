import { expect, type Page } from "@playwright/test";

export { test } from "./browser-health";
export { expect };

export async function waitForHydration(page: Page, timeout = 10_000) {
  // The client mounts the gallery only after loading the Typst fonts.
  await expect(page.getByRole("heading", { name: "Render Typst from Dioxus state" })).toBeVisible({ timeout });
}
