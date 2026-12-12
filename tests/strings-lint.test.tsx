import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import ts from "typescript";

// S-5: all user-visible text lives in src/strings.ts. This gate fails when
// prose appears as a JSX text node or as a visible string attribute
// (aria-label, title, placeholder, alt) in src/App.tsx or src/components/**.

// vitest runs from the repo root — src/ sits right there
const SRC = resolve(process.cwd(), "src");

function walk(dir: string): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) out.push(...walk(p));
    else if (p.endsWith(".tsx")) out.push(p);
  }
  return out;
}

const FILES = [join(SRC, "App.tsx"), ...walk(join(SRC, "components"))];

// The explicit allowlist for non-prose: pure symbols, numerals, file names
// and technical tokens that carry no sentence. Everything with a word in it
// must live in src/strings.ts.
const ALLOWED = new Set<string>([
  "scripts/fetch-engine.sh", // a file name, not prose
  "ETA", // the technical token, followed by the value
]);

const VISIBLE_ATTRS = new Set(["aria-label", "title", "placeholder", "alt"]);
const WORD = /[A-Za-z]{2,}/;

function violations(): string[] {
  const found: string[] = [];
  for (const file of FILES) {
    const text = readFileSync(file, "utf8");
    const sf = ts.createSourceFile(
      file,
      text,
      ts.ScriptTarget.Latest,
      true,
      ts.ScriptKind.TSX,
    );
    const visit = (node: ts.Node) => {
      if (ts.isJsxText(node)) {
        const raw = node.getText().replace(/\/\*[\s\S]*?\*\//g, "").trim();
        if (raw && WORD.test(raw) && !ALLOWED.has(raw)) {
          found.push(`${file}: JSX text "${raw}"`);
        }
      } else if (ts.isJsxAttribute(node)) {
        const name = node.name.getText();
        if (
          VISIBLE_ATTRS.has(name) &&
          node.initializer &&
          ts.isStringLiteral(node.initializer)
        ) {
          const raw = node.initializer.text;
          if (raw && WORD.test(raw) && !ALLOWED.has(raw)) {
            found.push(`${file}: <${name}> "${raw}"`);
          }
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(sf);
  }
  return found;
}

describe("strings lint (S-5)", () => {
  it("keeps all prose in src/strings.ts", () => {
    expect(violations()).toEqual([]);
  });
});
