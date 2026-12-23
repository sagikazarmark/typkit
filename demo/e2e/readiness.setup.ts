import { expect, test } from "@playwright/test";

test("the fullstack demo starts and loads its browser fonts", async ({ page, baseURL }) => {
  // dx serves a loading page with HTTP 200 while compiling.
  const url = new URL("/_dioxus/build_status", baseURL);
  url.protocol = url.protocol === "https:" ? "wss:" : "ws:";
  const socket = new WebSocket(url);
  try {
    await new Promise<void>((resolve, reject) => {
      socket.onerror = () => reject(new Error(`Cannot connect to ${url}`));
      socket.onclose = () => reject(new Error(`${url} closed before Ready`));
      socket.onmessage = ({ data }) => {
        try {
          const status = JSON.parse(data);
          if (status.type === "Ready") resolve();
          if (status.type === "BuildError") reject(new Error(status.data.error));
        } catch (error) {
          reject(error);
        }
      };
    });
  } finally {
    socket.close();
  }

  await page.goto("/", { waitUntil: "commit" });
  await expect(page.getByRole("heading", { name: "Render Typst from Dioxus state" })).toBeVisible();
});
