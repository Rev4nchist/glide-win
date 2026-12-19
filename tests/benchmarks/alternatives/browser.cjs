// Only test our local document. A new, isolated context is created for each host.
const { chromium } = require("playwright-core");
const { pathToFileURL } = require("node:url");
const { join } = require("node:path");
const { randomBytes } = require("node:crypto");
const assert = require("node:assert/strict");

(async () => {
  for (const channel of ["chrome", "msedge"]) {
    const browser = await chromium.launch({ channel, headless: true });
    try {
      const context = await browser.newContext({ offline: true });
      const page = await context.newPage();
      const token = randomBytes(8).toString("hex");
      const key = (id) => "Lab " + token + " " + id;
      await page.goto(
        pathToFileURL(join(__dirname, "fixture.html")).href + "#" + token,
      );
      const search = page.getByRole("searchbox", {
        name: key("query"),
        exact: true,
      });
      const textbox = page.getByRole("textbox", {
        name: key("chat"),
        exact: true,
      });
      const block = page.locator(
        '[contenteditable="true"][aria-label="' + key("block") + '"]',
      );
      assert.equal(
        await page.getByRole("link", { name: key("doc") }).count(),
        1,
      );
      for (const item of [search, textbox, block])
        await item.fill("sample", { timeout: 3000 });
      await page
        .getByRole("button", { name: key("preview") })
        .click({ timeout: 3000 });
      await page.waitForFunction(
        () => document.title.endsWith("YYYY"),
        undefined,
        { timeout: 3000 },
      );
      console.log(
        JSON.stringify({
          host: channel === "msedge" ? "edge" : channel,
          version: browser.version(),
          engine: "playwright",
          page_confirmation: (await page.title()).slice(-4),
        }),
      );
    } finally {
      await browser.close();
    }
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
