#!/usr/bin/env node
// Copies finished illustrations into books/<slug>/: pictures.json (where each one goes) and
// pictures/<id>.svg. Run it again whenever the art changes; it replaces what it wrote before.
//
//   node scripts/import-book-pictures.mjs /data/coding/yap-book-art [slug...]
//
// A picture whose quote isn't in the paragraph it claims to follow is reported and left out,
// and the exit code is 1.
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [art, ...only] = process.argv.slice(2);
if (!art) throw new Error("Usage: node scripts/import-book-pictures.mjs <art directory> [slug...]");
const books = join(import.meta.dirname, "..", "books");
const json = (path) => JSON.parse(readFileSync(path, "utf8"));
// Quotes are typed by hand: spacing, punctuation and an opening dash may differ, letters may not.
const letters = (text) => text.normalize("NFKC").replace(/[^\p{L}\p{M}\p{N}]/gu, "");

let problems = 0;
for (const slug of only.length ? only : readdirSync(join(art, "books")).sort()) {
  const from = join(resolve(art), "books", slug), to = join(books, slug);
  const { chapters } = json(join(to, "source.json"));
  const plan = json(join(from, "plan.json"));
  // Several pictures can follow one paragraph; the plan lists them in reading order.
  const order = (plan.pictures ?? plan).map(({ id }) => id);
  const rank = (id) => (order.includes(id) ? order.indexOf(id) : order.length);
  const ids = readdirSync(join(from, "scenes")).filter((file) => file.endsWith(".mjs")).map((file) => file.slice(0, -4))
    .sort((a, b) => rank(a) - rank(b));

  const pictures = {}, drawings = new Map();
  let bytes = 0;
  for (const id of ids) {
    const problem = (why) => { problems++; console.log(`${slug}/${id}: ${why}`); };
    const { chapter, after, quote, alt } = (await import(pathToFileURL(join(from, "scenes", `${id}.mjs`)))).default;
    const drawing = join(from, "art", `${id}.svg`);
    if (!existsSync(drawing)) { problem("not drawn yet"); continue; }
    const follows = ({ text }) => letters(quote) && letters(text ?? "").includes(letters(quote));
    const paragraph = chapters[chapter]?.paragraphs[after];
    if (!paragraph || !follows(paragraph)) {
      const found = chapters.flatMap((c) => c.paragraphs.flatMap((p, i) => (follows(p) ? [`${c.position}:${i}`] : [])));
      problem(`paragraph ${chapter}:${after} doesn't have “${quote}” (found at: ${found.join(", ") || "nowhere"})`);
      continue;
    }
    if (!alt?.trim()) { problem("no alt text"); continue; }
    const svg = readFileSync(drawing, "utf8");
    const [, width, height] = svg.match(/^<svg [^>]*viewBox="0 0 (\d+) (\d+)"/);
    (pictures[chapter] ??= []).push({ after, file: `${id}.svg`, width: Number(width), height: Number(height), alt });
    drawings.set(`${id}.svg`, svg);
    bytes += svg.length;
  }
  for (const list of Object.values(pictures)) list.sort((a, b) => a.after - b.after);

  mkdirSync(join(to, "pictures"), { recursive: true });
  for (const file of readdirSync(join(to, "pictures"))) if (!drawings.has(file)) rmSync(join(to, "pictures", file));
  for (const [file, svg] of drawings) writeFileSync(join(to, "pictures", file), svg);
  writeFileSync(join(to, "pictures.json"), JSON.stringify(pictures, null, 2) + "\n");
  console.log(`${slug}: ${drawings.size} pictures in ${Object.keys(pictures).length} of ${chapters.length} chapters, ${Math.round(bytes / 1000)} KB`);
}
if (problems) { console.log(`${problems} pictures left out`); process.exit(1); }
