import { expect, test } from "./fixtures";
import { readFile } from "node:fs/promises";

test("a direct link renders Typst to HTML in the browser", async ({ page }) => {
  const response = await page.goto("/minimal");
  expect(await response?.text()).toContain("<title>diotypst demo</title>");
  await expect(page.locator(".typst-preview")).toContainText("Dioxus + Typst");
});

test("the native render route returns a PDF download", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name === "worker", "The Worker only proxies packages.");
  await page.goto("/server");
  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download PDF from the server" }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("server-document.pdf");
  const bytes = await readFile(await download.path());
  expect(bytes.subarray(0, 5).toString()).toBe("%PDF-");
});
