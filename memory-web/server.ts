import { stat } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { file, serve } from "bun";

const root = resolve(join(import.meta.dir, "dist"));
const port = Number(process.env.PORT ?? 4327);

async function resolveFile(pathname: string) {
  let rel: string;
  try {
    rel = decodeURIComponent(pathname).replace(/^\/+/, "");
  } catch {
    return null;
  }

  const candidates = [
    rel,
    join(rel, "index.html"),
    rel.endsWith(".html") ? rel : `${rel}.html`,
  ];

  for (const candidate of candidates) {
    const path = resolve(root, candidate);
    if (path !== root && !path.startsWith(root + sep)) continue;
    try {
      if ((await stat(path)).isFile()) return file(path);
    } catch {
      // Try the next candidate.
    }
  }

  return null;
}

serve({
  port,
  hostname: "0.0.0.0",
  async fetch(req) {
    const entry = await resolveFile(new URL(req.url).pathname);
    if (entry) return new Response(entry);
    return new Response("Not Found", { status: 404 });
  },
});
