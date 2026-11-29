import { chromium } from "playwright";
import fs from "node:fs";
import path from "node:path";

const out = path.resolve("../design/shots");
fs.mkdirSync(out, { recursive: true });

const variants = [
  ["k", 4181],
  ["l", 4182],
  ["m", 4183],
  ["n", 4184],
  ["o", 4185],
];

const routes = [
  ["home", "/"],
  ["about", "/about"],
  ["blog", "/blog"],
];

const browser = await chromium.launch();

for (const [id, port] of variants) {
  for (const theme of ["light", "dark"]) {
    for (const [routeName, routePath] of routes) {
      const context = await browser.newContext({
        viewport: { width: 1440, height: 900 },
        deviceScaleFactor: 1,
        colorScheme: theme,
        locale: "en-US",
        timezoneId: "UTC",
        reducedMotion: "reduce",
      });
      const page = await context.newPage();
      await page.goto(`http://127.0.0.1:${port}${routePath}`, { waitUntil: "load" });
      await page.evaluate(() => document.fonts.ready);
      await page.waitForTimeout(400);
      await page.screenshot({ path: path.join(out, `${id}-${routeName}-${theme}.png`) });
      await context.close();
      console.log(`${id}-${routeName}-${theme}`);
    }
  }
  // mobile, light
  {
    const context = await browser.newContext({
      viewport: { width: 390, height: 844 },
      deviceScaleFactor: 1,
      colorScheme: "light",
      locale: "en-US",
      timezoneId: "UTC",
      reducedMotion: "reduce",
    });
    const page = await context.newPage();
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: "load" });
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(400);
    await page.screenshot({ path: path.join(out, `${id}-mobile-light.png`) });
    await context.close();
    console.log(`${id}-mobile-light`);
  }
}

await browser.close();
