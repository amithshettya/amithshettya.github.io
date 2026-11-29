import fs from "node:fs";
import path from "node:path";
import pixelmatch from "pixelmatch";
import { PNG } from "pngjs";
import { slugify } from "./lib/routes.mjs";

const args = Object.fromEntries(
  process.argv.slice(2).reduce((acc, cur, i, arr) => {
    if (cur.startsWith("--")) acc.push([cur.slice(2), arr[i + 1] ?? true]);
    return acc;
  }, []),
);

const BASELINE = path.resolve(args.baseline || "baseline");
const CANDIDATE = path.resolve(args.candidate || "candidate");
const DIFF = path.resolve(args.diff || "diff");
const REPORT = path.resolve(args.report || "REPORT.md");

fs.mkdirSync(DIFF, { recursive: true });

const baseManifest = JSON.parse(fs.readFileSync(path.join(BASELINE, "manifest.json"), "utf8"));
let candManifest;
try {
  candManifest = JSON.parse(fs.readFileSync(path.join(CANDIDATE, "manifest.json"), "utf8"));
} catch {
  console.error(`No candidate manifest at ${CANDIDATE}/manifest.json — capture the Rust build first.`);
  process.exit(2);
}

const candByKey = new Map(
  candManifest.records.map((r) => [`${r.route}|${r.theme}|${r.viewport}`, r]),
);

const rows = [];

for (const b of baseManifest.records) {
  const key = `${b.route}|${b.theme}|${b.viewport}`;
  const c = candByKey.get(key);
  const slug = slugify(b.route);
  const prefix = `${slug}__${b.theme}__${b.viewport}`;

  const row = {
    route: b.route,
    theme: b.theme,
    viewport: b.viewport,
    missingCandidate: !c,
    shots: {},
    metrics: {},
  };

  if (c) {
    const maxRectDelta = (() => {
      let max = 0;
      for (const sel of Object.keys(b.rects || {})) {
        const br = b.rects[sel];
        const cr = c.rects?.[sel];
        if (!cr) { max = Math.max(max, 9999); continue; }
        for (const k of ["x", "y", "w", "h"]) {
          max = Math.max(max, Math.abs((br[k] ?? 0) - (cr[k] ?? 0)));
        }
      }
      return Math.round(max * 100) / 100;
    })();

    row.metrics = {
      textHashMatch: b.textHash === c.textHash,
      textLength: { baseline: b.textLength, candidate: c.textLength },
      scrollHeight: { baseline: b.scrollHeight, candidate: c.scrollHeight },
      maxRectDelta,
      darkClass: { baseline: b.dark, candidate: c.dark },
      consoleErrors: c.consoleErrors || [],
    };
  }

  for (const variant of ["viewport", "full"]) {
    const bp = path.join(BASELINE, `${prefix}__${variant}.png`);
    const cp = path.join(CANDIDATE, `${prefix}__${variant}.png`);
    if (!fs.existsSync(bp) || !fs.existsSync(cp)) {
      row.shots[variant] = { status: "missing" };
      continue;
    }
    const imgB = PNG.sync.read(fs.readFileSync(bp));
    const imgC = PNG.sync.read(fs.readFileSync(cp));

    if (imgB.width !== imgC.width || imgB.height !== imgC.height) {
      row.shots[variant] = {
        status: "size-mismatch",
        baseline: { w: imgB.width, h: imgB.height },
        candidate: { w: imgC.width, h: imgC.height },
      };
      continue;
    }

    const diff = new PNG({ width: imgB.width, height: imgB.height });
    const diffPixels = pixelmatch(imgB.data, imgC.data, diff.data, imgB.width, imgB.height, {
      threshold: 0.1,
      includeAA: false, // P0 gate: ignore antialiasing-only noise
      alpha: 0.1,
    });

    // Second pass: strict, antialiasing included, reported but not gated (P1).
    const diffStrict = new PNG({ width: imgB.width, height: imgB.height });
    const diffPixelsStrict = pixelmatch(
      imgB.data,
      imgC.data,
      diffStrict.data,
      imgB.width,
      imgB.height,
      { threshold: 0.1, includeAA: true, alpha: 0.1 },
    );

    const total = imgB.width * imgB.height;
    const diffFile = path.join(DIFF, `${prefix}__${variant}.diff.png`);
    fs.writeFileSync(diffFile, PNG.sync.write(diff));

    row.shots[variant] = {
      status: diffPixels === 0 ? "pass" : "diff",
      diffPixels,
      diffPct: Math.round((diffPixels / total) * 1e6) / 1e4,
      diffPixelsStrict,
      diffPctStrict: Math.round((diffPixelsStrict / total) * 1e6) / 1e4,
      totalPixels: total,
      diffFile,
    };
  }

  rows.push(row);
}

const pass = rows.filter(
  (r) =>
    !r.missingCandidate &&
    r.shots.viewport?.status === "pass" &&
    r.shots.full?.status === "pass" &&
    r.metrics.textHashMatch &&
    r.metrics.maxRectDelta <= 1,
);

const summary = {
  generatedAt: new Date().toISOString(),
  baseline: baseManifest.label,
  candidate: candManifest.label,
  total: rows.length,
  passed: pass.length,
  failed: rows.length - pass.length,
};

const lines = [
  `# Visual parity report`,
  ``,
  `- Baseline: **${baseManifest.label}** (${baseManifest.capturedAt})`,
  `- Candidate: **${candManifest.label}** (${candManifest.capturedAt})`,
  `- States: **${summary.passed}/${summary.total} pass** (P0: 0 differing pixels ignoring AA, text identical, geometry within 1px)`,
  ``,
  `| Route | Theme | Viewport | Pixels (AA off) | Pixels (AA on) | Geometry Δ | Text | Status |`,
  `|---|---|---|---|---|---|---|---|`,
];

for (const r of rows) {
  const v = r.shots.viewport || {};
  const f = r.shots.full || {};
  const px = v.status === "pass" && f.status === "pass" ? "0" : `${v.diffPixels ?? "?"} / ${f.diffPixels ?? "?"}`;
  const strict = `${v.diffPixelsStrict ?? "?"} / ${f.diffPixelsStrict ?? "?"}`;
  const status = pass.includes(r) ? "✅ pass" : "❌ fail";
  lines.push(
    `| \`${r.route}\` | ${r.theme} | ${r.viewport} | ${px} | ${strict} | ${r.metrics.maxRectDelta ?? "?"} | ${
      r.metrics.textHashMatch ? "✅" : "❌"
    } | ${status} |`,
  );
}

lines.push(
  ``,
  `Diff images: \`visual/diff/*.diff.png\` (red = differing pixels).`,
  `Machine-readable: \`visual/report.json\`. Raw: \`visual/baseline/\`, \`visual/candidate/\`.`,
);

fs.writeFileSync(path.join(path.dirname(REPORT), "report.json"), JSON.stringify({ summary, rows }, null, 2));
fs.writeFileSync(REPORT, lines.join("\n") + "\n");

console.log(`Parity: ${summary.passed}/${summary.total} states pass`);
for (const r of rows) {
  if (pass.includes(r)) continue;
  const v = r.shots.viewport || {};
  console.log(
    `  FAIL ${r.route} ${r.theme}/${r.viewport} px=${v.diffPixels ?? "?"} geom=${r.metrics.maxRectDelta ?? "?"} text=${r.metrics.textHashMatch ? "ok" : "DIFF"}`,
  );
}
