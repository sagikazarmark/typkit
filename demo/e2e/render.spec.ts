import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

test("a direct link renders Typst to HTML in the browser", async ({ page }) => {
  await page.goto("/minimal");
  await expect(page.locator(".typst-preview")).toContainText("Dioxus + Typst");
});

test("the native render route returns a PDF download", async ({ page }) => {
  await page.goto("/server");
  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download PDF from the server" }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("server-document.pdf");
  const bytes = await readFile(await download.path());
  expect(bytes.subarray(0, 5).toString()).toBe("%PDF-");
});
