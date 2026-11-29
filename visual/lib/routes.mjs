import fs from "node:fs";
import path from "node:path";

/**
 * Build the parity route list from the frozen React baseline.
 * Routes are derived from the generated post data, not hand-maintained,
 * so the manifest cannot drift from the real site.
 */
export function buildRoutes(repoRoot) {
  const generated = path.join(repoRoot, "src/generated/blog-posts.ts");
  const src = fs.readFileSync(generated, "utf8");

  const posts = [...src.matchAll(/"category":\s*"([^"]+)",\s*"slug":\s*"([^"]+)"/g)].map(
    (m) => ({ category: m[1], slug: m[2] }),
  );

  const categories = [...new Set(posts.map((p) => p.category))];

  const routes = [
    { path: "/", name: "home", kind: "page" },
    { path: "/about", name: "about", kind: "page" },
    { path: "/blog", name: "blog-index", kind: "page" },
    ...categories.map((c) => ({
      path: `/blog/${c}`,
      name: `category-${c}`,
      kind: "category",
    })),
    ...posts.map((p) => ({
      path: `/blog/${p.category}/${p.slug}`,
      name: `post-${p.slug}`,
      kind: "post",
    })),
    { path: "/404-parity-check", name: "not-found", kind: "404" },
  ];

  return { routes, posts, categories };
}

export function slugify(routePath) {
  const s = routePath.replace(/^\/+|\/+$/g, "").replace(/[^a-zA-Z0-9]+/g, "_");
  return s.length ? s : "home";
}
