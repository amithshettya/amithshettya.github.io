import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { chromium } from "playwright";
import { buildRoutes, slugify } from "./lib/routes.mjs";
import { attachFontCache } from "./lib/fontcache.mjs";

const args = Object.fromEntries(
  process.argv.slice(2).reduce((acc, cur, i, arr) => {
    if (cur.startsWith("--")) acc.push([cur.slice(2), arr[i + 1] ?? true]);
    return acc;
  }, []),
);

const BASE = args.base || "http://localhost:4173";
const OUT = path.resolve(args.out || "baseline");
const REPO = path.resolve(args.repo || "../../amithshettya.github.io");
const LABEL = args.label || path.basename(OUT);

const VIEWPORTS = [
  { name: "desktop", width: 1440, height: 900 },
  { name: "mobile", width: 390, height: 844 },
];
const THEMES = ["light", "dark"];

const { routes } = buildRoutes(REPO);

fs.mkdirSync(OUT, { recursive: true });

const ANTI_NOISE_CSS = `
  *, *::before, *::after {
    animation: none !important;
    transition: none !important;
    caret-color: transparent !important;
    scroll-behavior: auto !important;
  }
`;

async function settle(page) {
  await page.evaluate(() => document.fonts.ready);
  await page.evaluate(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))),
  );
  await page.waitForTimeout(150);
}

async function metrics(page) {
  return page.evaluate(() => {
    const rects = {};
    for (const sel of ["header", "aside", "main", "article", "h1", "footer"]) {
      const el = document.querySelector(sel);
      if (!el) continue;
      const r = el.getBoundingClientRect();
      rects[sel] = {
        x: Math.round(r.x * 100) / 100,
        y: Math.round(r.y * 100) / 100,
        w: Math.round(r.width * 100) / 100,
        h: Math.round(r.height * 100) / 100,
      };
    }
    const text = document.body.innerText.replace(/\s+/g, " ").trim();
    return {
      title: document.title,
      scrollHeight: document.documentElement.scrollHeight,
      scrollWidth: document.documentElement.scrollWidth,
      textLength: text.length,
      textHash: null, // filled below
      text,
      rects,
      dark: document.documentElement.classList.contains("dark"),
    };
  });
}

function sha256(s) {
  return crypto.createHash("sha256").update(s).digest("hex");
}

async function captureMatrix(browser) {
  const records = [];

  for (const vp of VIEWPORTS) {
    for (const theme of THEMES) {
      const context = await browser.newContext({
        viewport: { width: vp.width, height: vp.height },
        deviceScaleFactor: 1,
        locale: "en-US",
        timezoneId: "UTC",
        colorScheme: theme,
        reducedMotion: "reduce",
        javaScriptEnabled: true,
      });
      await attachFontCache(context, path.resolve(".cache/fonts"));
      const page = await context.newPage();
      const consoleErrors = [];
      page.on("console", (m) => {
        if (m.type() === "error") consoleErrors.push(m.text());
      });
      page.on("pageerror", (e) => consoleErrors.push(String(e)));

      for (const route of routes) {
        const slug = slugify(route.path);
        const key = `${slug}__${theme}__${vp.name}`;
        const errorsBefore = consoleErrors.length;

        const res = await page.goto(BASE + route.path, {
          waitUntil: "load",
          timeout: 30_000,
        });
        await settle(page);
        await page.addStyleTag({ content: ANTI_NOISE_CSS });
        await settle(page);

        const m = await metrics(page);
        m.textHash = sha256(m.text);
        delete m.text;

        await page.screenshot({
          path: path.join(OUT, `${key}__viewport.png`),
          animations: "disabled",
        });
        await page.screenshot({
          path: path.join(OUT, `${key}__full.png`),
          fullPage: true,
          animations: "disabled",
        });

        records.push({
          route: route.path,
          name: route.name,
          kind: route.kind,
          theme,
          viewport: vp.name,
          status: res ? res.status() : null,
          ...m,
          consoleErrors: consoleErrors.slice(errorsBefore),
        });
        console.log(`  ${key}`);
      }

      await context.close();
    }
  }

  return records;
}

async function crawl(browser) {
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    locale: "en-US",
    timezoneId: "UTC",
    reducedMotion: "reduce",
  });
  await attachFontCache(context, path.resolve(".cache/fonts"));
  const page = await context.newPage();

  const results = [];
  const visited = new Set();

  // Collect internal links from every known route.
  const queue = routes.map((r) => r.path);
  for (const start of queue) {
    if (visited.has(start)) continue;
    visited.add(start);
    await page.goto(BASE + start, { waitUntil: "load" });
    await settle(page);

    const hrefs = await page.evaluate(() =>
      [...document.querySelectorAll("a[href]")]
        .map((a) => a.getAttribute("href"))
        .filter((h) => h && h.startsWith("/") && !h.startsWith("//")),
    );

    for (const href of new Set(hrefs)) {
      const url = href.split("#")[0];
      if (visited.has(url)) continue;
      if (/\.(pdf|zip|png|jpe?g|svg|gif|webp|ico|xml|txt)$/i.test(url)) {
        results.push({ from: start, to: url, status: "skipped-asset", ok: true });
        continue;
      }
      visited.add(url);
      try {
        const resp = await page.goto(BASE + url, { waitUntil: "load", timeout: 15_000 });
        await settle(page);
        const info = await page.evaluate(() => ({
          title: document.title,
          textLength: document.body.innerText.trim().length,
        }));
        results.push({
          from: start,
          to: url,
          status: resp ? resp.status() : null,
          ...info,
          ok: !!resp && resp.status() === 200 && info.textLength > 100,
        });
      } catch (err) {
        results.push({ from: start, to: url, status: "error", error: String(err), ok: false });
      }
    }
  }

  // Real click test: click the primary nav link and assert client-side navigation.
  await page.goto(BASE + "/", { waitUntil: "load" });
  await settle(page);
  let clickOk = false;
  const blogLink = page.locator('a[href="/blog"]').first();
  if (await blogLink.count()) {
    await blogLink.click();
    await page.waitForURL("**/blog", { timeout: 5000 });
    clickOk = page.url().endsWith("/blog");
  }

  await context.close();
  return { links: results, clickTest: { target: "/blog", ok: clickOk } };
}

const browser = await chromium.launch();
console.log(`Capturing ${LABEL} from ${BASE} (${routes.length} routes x 2 themes x 2 viewports)`);

const records = await captureMatrix(browser);

// Persist captures before crawling so a crawl failure never loses screenshots.
const manifest = {
  label: LABEL,
  base: BASE,
  repo: REPO,
  capturedAt: new Date().toISOString(),
  browser: "chromium (playwright)",
  viewports: VIEWPORTS,
  themes: THEMES,
  routes,
  records,
};
fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(manifest, null, 2));

console.log("Crawling internal links...");
let crawled;
try {
  crawled = await crawl(browser);
} catch (err) {
  crawled = { links: [], clickTest: { target: "/blog", ok: false }, error: String(err) };
} finally {
  await browser.close();
}
fs.writeFileSync(path.join(OUT, "crawl.json"), JSON.stringify(crawled, null, 2));

const shots = records.length * 2;
const failedCrawl = crawled.links.filter((l) => !l.ok);
console.log(`\nDone: ${records.length} page states, ${shots} screenshots -> ${OUT}`);
console.log(`Crawl: ${crawled.links.length} links checked, ${failedCrawl.length} failed; click test ${crawled.clickTest.ok ? "ok" : "FAILED"}`);
if (failedCrawl.length) {
  for (const f of failedCrawl.slice(0, 10)) console.log(`  FAIL ${f.to} (${f.status}, ${f.textLength} chars)`);
}
