#!/usr/bin/env node
// Context & documentation freshness gate (#56).
// Mechanical checks only — prose facts (test counts, session narratives,
// "latest release") stay a human/agent audit responsibility. See AGENTS.md
// rule 14 and CONTEXT.md "Docs freshness gate".
//
// Usage: node scripts/check-context.mjs [--root <repo>]

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_ROOT = path.resolve(HERE, "..");

const CONTEXT_DIR = "docs/context";
const ITERATION_RE = /^(\d{2})_[A-Za-z0-9_.-]+\.context\.md$/;
const RELEASE_NOTES_DIR = ".github/release-notes";

// A file that is not a work iteration but back-fills the starting state.
const TEMPLATE_EXEMPT = new Set(["00_v0.0.1_baseline.context.md"]);

// Accepted headings for each template section (case-insensitive). The
// historical files phrase headings differently, so each category is a set
// of honest synonyms, not one brittle literal.
const REQUIRED_SECTIONS = [
  {
    key: "request/goal",
    re: /^#{2,3}\s+.*\b(request|goal|outcome|why this iteration existed|what was asked|what was wrong with|the bug|what was in the release)\b/i,
  },
  {
    key: "what was built",
    re: /^#{2,3}\s+.*\b(what was built|what changed|what was done|what happened|the fix|the tag run|the five defects|the readme|the release|the run|the queue|the download tab|the history store|pr [0-9]+|the p1|the v0\.|macos job)\b/i,
  },
  {
    key: "why",
    re: /^#{2,3}\s+.*\bwhy\b/i,
  },
  {
    key: "what went wrong",
    re: /^#{2,3}\s+.*\b(what went wrong|failed|failures|mistake|bugs?|defects|broken)\b/i,
  },
  {
    key: "evidence",
    re: /^#{2,3}\s+.*\b(evidence|proof|verification|verified|result|results|tests)\b/i,
  },
  {
    key: "how to work",
    re: /^#{2,3}\s+.*\b(how to work|how to use|how to re-run|what changes for|how it went|how it was)\b/i,
  },
  {
    key: "left open",
    re: /^#{2,3}\s+.*\b(left open|open|only the owner)\b/i,
  },
];

// Files scanned for relative markdown links/images.
const LINK_FILES = [
  "CONTEXT.md",
  "AGENTS.md",
  `${CONTEXT_DIR}/README.md`,
  "PLAN.md",
  "README.md",
  "docs/verification.md",
  "docs/brand.md",
  "docs/platforms.md",
  "THIRD-PARTY-LICENSES.md",
];

const fail = (file, message) => `${file}: ${message}`;
const read = (root, rel) => fs.readFileSync(path.join(root, rel), "utf8");
const exists = (root, rel) => fs.existsSync(path.join(root, rel));
const relList = (root, dir) =>
  fs.existsSync(path.join(root, dir))
    ? fs
        .readdirSync(path.join(root, dir), { withFileTypes: true })
        .filter((d) => d.isFile())
        .map((d) => d.name)
        .sort()
    : [];

function parseIndex(root) {
  const file = `${CONTEXT_DIR}/README.md`;
  if (!exists(root, file)) return { rows: [], failures: [fail(file, "missing")] };
  const text = read(root, file);
  const rows = [];
  const failures = [];
  for (const line of text.split(/\r?\n/)) {
    // Index rows look like: | 00 | [title](00_file.context.md) | what |
    const m = line.match(/^\|\s*(\d{2})\s*\|\s*\[[^\]]*\]\(([^)]+)\)\s*\|/);
    if (m) rows.push({ num: m[1], target: m[2].trim() });
  }
  const counts = new Map();
  for (const row of rows) {
    counts.set(row.target, (counts.get(row.target) ?? 0) + 1);
    if (!exists(root, `${CONTEXT_DIR}/${row.target}`)) {
      failures.push(fail(file, `index row ${row.num} points to missing file ${row.target}`));
    }
    const fileNum = row.target.match(/^(\d{2})_/)?.[1];
    if (fileNum && fileNum !== row.num) {
      failures.push(
        fail(file, `index row ${row.num} points to ${row.target} (number ${fileNum} disagrees)`),
      );
    }
    if (!ITERATION_RE.test(row.target)) {
      failures.push(fail(file, `index target ${row.target} is not NN_name.context.md`));
    }
  }
  for (const [target, n] of counts) {
    if (n > 1) failures.push(fail(file, `${target} is listed ${n} times`));
  }
  return { rows, failures };
}

function checkIndexAndFiles(root) {
  const failures = [];
  const { rows, failures: indexFailures } = parseIndex(root);
  failures.push(...indexFailures);
  const files = relList(root, CONTEXT_DIR).filter((f) => f.endsWith(".context.md"));
  const indexed = new Set(rows.map((r) => r.target));
  for (const f of files) {
    if (!ITERATION_RE.test(f)) {
      failures.push(fail(`${CONTEXT_DIR}/${f}`, "does not match NN_name.context.md"));
    }
    if (!indexed.has(f)) {
      failures.push(fail(`${CONTEXT_DIR}/${f}`, "not listed in docs/context/README.md"));
    }
  }
  for (const r of rows) {
    if (!files.includes(r.target)) {
      // Missing-file case already reported; keep this only for non-context targets
      if (!r.target.endsWith(".context.md")) {
        failures.push(fail(`${CONTEXT_DIR}/README.md`, `index target ${r.target} is not a context file`));
      }
    }
  }

  // Contiguous numbering from the first to the newest, needing no gap.
  const nums = files
    .map((f) => f.match(/^(\d{2})_/)?.[1])
    .filter(Boolean)
    .map(Number)
    .sort((a, b) => a - b);
  if (nums.length) {
    for (let n = 0; n <= nums[nums.length - 1]; n++) {
      if (!nums.includes(n)) {
        failures.push(
          fail(`${CONTEXT_DIR}`, `iteration numbering gap: no ${String(n).padStart(2, "0")}_*.context.md`),
        );
      }
    }
  }
  return failures;
}

function stripCodeBlocks(text) {
  // Remove fenced blocks and inline code so example paths/links never count.
  return text
    .replace(/```[\s\S]*?```/g, "")
    .replace(/~~~[\s\S]*?~~~/g, "")
    .replace(/`[^`\n]*`/g, "");
}

function checkIterationFile(root, file) {
  const failures = [];
  const rel = `${CONTEXT_DIR}/${file}`;
  const text = read(root, rel);
  const num = file.match(/^(\d{2})_/)[1];
  const lines = text.split(/\r?\n/);
  const h1 = lines.find((l) => /^#\s+/.test(l));
  if (!h1) {
    failures.push(fail(rel, "missing level-1 title"));
  } else if (!new RegExp(`^#\\s+${num}(?:\\b|\\s|—|–|-)`).test(h1)) {
    failures.push(fail(rel, `title must start '# ${num} ' (got '${h1.trim()}')`));
  }
  const head = lines.slice(0, 40).join("\n");
  if (!/^\|\s*---\s*\|\s*---\s*\|\s*$/m.test(head)) {
    failures.push(fail(rel, "missing the header table near the top"));
  }
  if (!TEMPLATE_EXEMPT.has(file)) {
    const headings = lines.filter((l) => /^#{2,3}\s+/.test(l));
    for (const section of REQUIRED_SECTIONS) {
      if (!headings.some((h) => section.re.test(h))) {
        failures.push(fail(rel, `missing required section: ${section.key}`));
      }
    }
  }
  return failures;
}

function checkLinksIn(root, rel) {
  const failures = [];
  if (!exists(root, rel)) return failures;
  const text = stripCodeBlocks(read(root, rel));
  const re = /!?\[[^\]]*\]\(([^)\s]+)(?:\s+["'][^)]*["'])?\)/g;
  let m;
  while ((m = re.exec(text))) {
    let target = m[1].trim().replace(/^<|>$/g, "");
    if (!target || target.startsWith("#")) continue;
    if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(target)) continue; // http:, https:, mailto:…
    const hash = target.indexOf("#");
    if (hash >= 0) target = target.slice(0, hash);
    if (!target) continue;
    try {
      target = decodeURIComponent(target);
    } catch {
      // keep raw target
    }
    const cleaned = target.replace(/^\/+/, "");
    const resolved = target.startsWith("/")
      ? path.join(root, cleaned)
      : path.resolve(root, path.dirname(rel), target);
    const inside = resolved === root || resolved.startsWith(root + path.sep);
    if (!inside || !fs.existsSync(resolved)) {
      failures.push(fail(rel, `relative link/image target does not exist: ${m[1]}`));
    }
  }
  return failures;
}

function checkLinks(root) {
  const files = [...LINK_FILES];
  for (const f of relList(root, CONTEXT_DIR).filter((f) => f.endsWith(".context.md"))) {
    files.push(`${CONTEXT_DIR}/${f}`);
  }
  return files.flatMap((f) => checkLinksIn(root, f));
}

function checkAgentsPaths(root) {
  const failures = [];
  const rel = "AGENTS.md";
  if (!exists(root, rel)) return [fail(rel, "missing")];
  const text = stripCodeBlocks(read(root, rel));
  // Scripts referenced anywhere in AGENTS.md (e.g. scripts/foo.sh, scripts/foo.mjs).
  const scriptRe = /\bscripts\/[A-Za-z0-9_.-]+\.(?:sh|mjs|js)\b/g;
  for (const m of text.matchAll(scriptRe)) {
    if (!exists(root, m[0])) failures.push(fail(rel, `referenced script does not exist: ${m[0]}`));
  }
  // Inline-code paths under the repo's known top-level roots, ignoring
  // placeholders, globs and directory notation that is intentionally generic.
  const codeSpans = [...read(root, rel).matchAll(/`([^`\n]+)`/g)].map((m) => m[1]);
  const pathPrefix = /^(?:src\/|src-tauri\/|scripts\/|docs\/|tests\/|brand\/|licenses\/|\.github\/)/;
  for (const raw of codeSpans) {
    const token = raw.trim().replace(/[),.;:]+$/, "");
    if (!pathPrefix.test(token)) continue;
    if (/[*<>{}]|\.\.\.|…|NN|\bvX|engine\/$/.test(token)) continue;
    // Explicitly quoted commands/patterns are not paths.
    if (/[\s"'=]/.test(token)) continue;
    if (token.endsWith("/")) continue; // directory references are checked loosely by scripts below
    if (!exists(root, token)) failures.push(fail(rel, `referenced path does not exist: ${token}`));
  }
  return failures;
}

function checkVersionsAndReleaseNotes(root) {
  const failures = [];
  const versions = [];
  const add = (file, version) => {
    if (typeof version !== "string" || !version.trim()) {
      failures.push(fail(file, "could not read version"));
    } else versions.push({ file, version: version.trim() });
  };
  try {
    add("package.json", JSON.parse(read(root, "package.json")).version);
  } catch (e) {
    failures.push(fail("package.json", `invalid JSON: ${e.message}`));
  }
  try {
    const lock = JSON.parse(read(root, "package-lock.json"));
    add("package-lock.json", lock.version);
    const rootPkg = lock.packages?.[""]?.version;
    if (rootPkg !== undefined && rootPkg !== lock.version) {
      failures.push(
        fail("package-lock.json", `version ${lock.version} disagrees with packages[""].version ${rootPkg}`),
      );
    }
  } catch (e) {
    failures.push(fail("package-lock.json", `invalid JSON: ${e.message}`));
  }
  try {
    add("src-tauri/tauri.conf.json", JSON.parse(read(root, "src-tauri/tauri.conf.json")).version);
  } catch (e) {
    failures.push(fail("src-tauri/tauri.conf.json", `invalid JSON: ${e.message}`));
  }
  try {
    const cargo = read(root, "src-tauri/Cargo.toml");
    const pkg = cargo.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
    add("src-tauri/Cargo.toml", pkg?.[1]);
  } catch (e) {
    failures.push(fail("src-tauri/Cargo.toml", `unreadable: ${e.message}`));
  }
  try {
    const lock = read(root, "src-tauri/Cargo.lock");
    const entry = lock.match(/^name\s*=\s*"winch"\r?\nversion\s*=\s*"([^"]+)"/m);
    add("src-tauri/Cargo.lock", entry?.[1]);
  } catch (e) {
    failures.push(fail("src-tauri/Cargo.lock", `unreadable: ${e.message}`));
  }
  const distinct = [...new Set(versions.map((v) => v.version))];
  if (distinct.length > 1) {
    failures.push(
      fail(
        "manifests",
        `versions disagree: ${versions.map((v) => `${v.file}=${v.version}`).join(", ")}`,
      ),
    );
  }
  if (distinct.length === 1) {
    const version = distinct[0];
    const notes = `${RELEASE_NOTES_DIR}/v${version}.md`;
    if (!exists(root, notes)) {
      failures.push(fail(notes, `release notes for manifest version ${version} are missing`));
    } else if (!read(root, notes).includes("<!-- pipelines -->")) {
      failures.push(fail(notes, "missing required <!-- pipelines --> marker"));
    }
  }
  return failures;
}

export function checkContext(root = DEFAULT_ROOT) {
  return [
    ...checkIndexAndFiles(root),
    ...relList(root, CONTEXT_DIR)
      .filter((f) => f.endsWith(".context.md"))
      .flatMap((f) => checkIterationFile(root, f)),
    ...checkLinks(root),
    ...checkAgentsPaths(root),
    ...checkVersionsAndReleaseNotes(root),
  ];
}

const cliRootArg = process.argv.indexOf("--root");
const root = cliRootArg >= 0 ? path.resolve(process.argv[cliRootArg + 1]) : DEFAULT_ROOT;
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const failures = checkContext(root);
  if (failures.length) {
    for (const line of failures) console.error(`check-context: FAIL — ${line}`);
    console.error(`check-context: ${failures.length} problem(s)`);
    process.exit(1);
  }
  const count = fs
    .readdirSync(path.join(root, CONTEXT_DIR))
    .filter((f) => f.endsWith(".context.md")).length;
  console.log(
    `check-context: OK — ${count} iteration files indexed, linked and complete; manifests agree; release notes present`,
  );
}
