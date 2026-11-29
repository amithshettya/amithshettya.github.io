import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";

const FONT_HOSTS = new Set([
  "fonts.googleapis.com",
  "fonts.gstatic.com",
  "api.fontshare.com",
  "cdn.fontshare.com",
]);

/**
 * Cache every font CSS/woff2 response on disk the first time it is seen and
 * replay it afterwards. This removes network variance from screenshot runs
 * (the site loads Google Fonts + Fontshare at runtime), and lets later parity
 * runs work offline with byte-identical font files.
 */
export async function attachFontCache(context, cacheDir) {
  fs.mkdirSync(cacheDir, { recursive: true });

  await context.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (!FONT_HOSTS.has(url.hostname)) {
      return route.continue();
    }

    const key = crypto.createHash("sha256").update(url.href).digest("hex").slice(0, 24);
    const metaPath = path.join(cacheDir, `${key}.json`);
    const bodyPath = path.join(cacheDir, `${key}.bin`);

    if (fs.existsSync(metaPath) && fs.existsSync(bodyPath)) {
      const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));
      return route.fulfill({
        status: 200,
        headers: meta.headers,
        body: fs.readFileSync(bodyPath),
      });
    }

    try {
      const response = await route.fetch();
      const body = await response.body();
      const contentType = response.headers()["content-type"] || "application/octet-stream";
      const headers = { "content-type": contentType, "access-control-allow-origin": "*" };
      fs.writeFileSync(bodyPath, body);
      fs.writeFileSync(metaPath, JSON.stringify({ url: url.href, headers }, null, 2));
      return route.fulfill({ status: 200, headers, body });
    } catch {
      // Network unavailable and nothing cached: let it fail rather than hang.
      return route.abort();
    }
  });
}
