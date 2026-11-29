import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname);
const decisionsPath = path.join(root, "decisions.json");
const port = Number(process.env.REVIEW_PORT || 4180);

function readDecisions() {
  try {
    return JSON.parse(fs.readFileSync(decisionsPath, "utf8"));
  } catch {
    return {};
  }
}

function writeDecisions(data) {
  fs.writeFileSync(decisionsPath, JSON.stringify(data, null, 2) + "\n");
}

const types = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".png": "image/png",
  ".js": "text/javascript; charset=utf-8",
  ".json": "application/json",
};

const server = http.createServer((req, res) => {
  const url = new URL(req.url, `http://127.0.0.1:${port}`);

  if (url.pathname === "/decisions" && req.method === "GET") {
    res.writeHead(200, { "content-type": "application/json" });
    return res.end(JSON.stringify(readDecisions()));
  }

  if (url.pathname === "/decision" && req.method === "POST") {
    let body = "";
    req.on("data", (chunk) => (body += chunk));
    req.on("end", () => {
      try {
        const { variant, verdict } = JSON.parse(body);
        if (!/^[a-e]$/.test(variant) || !["yes", "no"].includes(verdict)) {
          res.writeHead(400).end("bad request");
          return;
        }
        const data = readDecisions();
        data[variant] = verdict;
        writeDecisions(data);
        res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(data));
      } catch {
        res.writeHead(400).end("bad request");
      }
    });
    return;
  }

  let rel = url.pathname === "/" ? "/review/index.html" : url.pathname;
  const file = path.resolve(root, "." + rel);
  if (!file.startsWith(root)) {
    res.writeHead(403).end();
    return;
  }
  fs.readFile(file, (err, data) => {
    if (err) {
      res.writeHead(404).end("not found");
      return;
    }
    res.writeHead(200, { "content-type": types[path.extname(file)] || "application/octet-stream" });
    res.end(data);
  });
});

server.listen(port, "127.0.0.1", () => {
  console.log(`review: http://127.0.0.1:${port}/`);
});
