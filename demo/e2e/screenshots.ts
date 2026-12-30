import path from "node:path";
import { test } from "./fixtures";

test("capture the editor and its rendered preview", async ({ page }, testInfo) => {
  await page.goto("/editor");
  await page.getByRole("button", { name: "Live preview" }).click();
  await page.getByLabel("Typst source editor").fill(`= Field notes

#let birds = ("Owl", "Jay", "Swift")

We spotted *#birds.len() species* today.

#for bird in birds [
  - #bird
]`);
  await page.locator(".typst-preview").getByText("Swift").waitFor();
  await page.evaluate(() => document.fonts.ready);
  const editor = page.getByRole("region", { name: "Example demo" }).first();
  await editor.evaluate((element) => element.scrollIntoView({ block: "center" }));
  await editor.screenshot({
    path: path.join(testInfo.project.outputDir, "preview.png"),
    animations: "disabled",
  });
});
