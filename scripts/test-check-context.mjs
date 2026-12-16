#!/usr/bin/env node
// Self-test for scripts/check-context.mjs (#56): builds tiny fixture repos in
// a temp dir, proves a clean fixture passes, then proves a broken index row,
// a duplicate/gap number, a broken relative link, a missing template section,
// a missing script referenced by AGENTS.md and a manifest/notes mismatch each
// fail with a clear one-line reason. Pure and offline; works on all runners.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { checkContext } from "./check-context.mjs";

const VERSION = "9.9.9";

function write(root, rel, body) {
  const target = path.join(root, rel);
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.writeFileSync(target, body);
}

function fixture() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "winch-check-context-"));
  write(root, "AGENTS.md", "# AGENTS.md\n\nRun `scripts/present.sh`.\n");
  write(root, "scripts/present.sh", "#!/bin/sh\necho ok\n");
  write(root, "CONTEXT.md", "# Context\n\nSee [README](README.md).\n");
  write(root, "README.md", "# Winch\n");
  write(
    root,
    "docs/context/README.md",
    "| # | File | What |\n| --- | --- | --- |\n| 00 | [Baseline](00_v0.0.1_baseline.context.md) | start |\n",
  );
  write(
    root,
    "docs/context/00_v0.0.1_baseline.context.md",
    "# 00 — baseline\n\n| | |\n| --- | --- |\n| Iteration | 00 |\n",
  );
  write(root, "package.json", JSON.stringify({ version: VERSION }));
  write(root, "package-lock.json", JSON.stringify({ version: VERSION, packages: { "": { version: VERSION } } }));
  write(root, "src-tauri/tauri.conf.json", JSON.stringify({ version: VERSION }));
  write(root, "src-tauri/Cargo.toml", `[package]\nname = "winch"\nversion = "${VERSION}"\n`);
  write(root, "src-tauri/Cargo.lock", `[[package]]\nname = "winch"\nversion = "${VERSION}"\n`);
  write(root, `.github/release-notes/v${VERSION}.md`, "Notes\n<!-- pipelines -->\n");
  return root;
}

function expectFailures(label, mutate, expected) {
  const root = fixture();
  try {
    const clean = checkContext(root);
    if (clean.length) throw new Error(`${label}: clean fixture failed: ${clean.join("; ")}`);
    mutate(root);
    const failures = checkContext(root);
    if (!failures.some((f) => f.includes(expected))) {
      throw new Error(`${label}: expected a failure containing "${expected}", got: ${failures.join("; ") || "(none)"}`);
    }
    console.log(`check-context self-test: PASS — ${label}`);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}

const append = (root, rel, text) => fs.appendFileSync(path.join(root, rel), text);

expectFailures("broken index target", (root) => {
  write(
    root,
    "docs/context/README.md",
    "| # | File | What |\n| --- | --- | --- |\n| 00 | [Baseline](00_missing.context.md) | start |\n",
  );
}, "points to missing file");

expectFailures("unindexed iteration file", (root) => {
  write(
    root,
    "docs/context/01_extra.context.md",
    "# 01 — extra\n\n| | |\n| --- | --- |\n",
  );
}, "not listed in docs/context/README.md");

expectFailures("numbering gap", (root) => {
  write(
    root,
    "docs/context/02_gap.context.md",
    "# 02 — gap\n\n| | |\n| --- | --- |\n",
  );
  append(
    root,
    "docs/context/README.md",
    "| 02 | [Gap](02_gap.context.md) | gap |\n",
  );
}, "iteration numbering gap: no 01_*.context.md");

expectFailures("broken relative link", (root) => {
  append(root, "CONTEXT.md", "\n[missing](docs/nope.md)\n");
}, "relative link/image target does not exist: docs/nope.md");

expectFailures("missing template section", (root) => {
  write(
    root,
    "docs/context/01_incomplete.context.md",
    "# 01 — incomplete\n\n| | |\n| --- | --- |\n| Iteration | 01 |\n\n## What was built\n\nSomething.\n",
  );
  append(root, "docs/context/README.md", "| 01 | [Incomplete](01_incomplete.context.md) | x |\n");
}, "missing required section");

expectFailures("AGENTS referenced script missing", (root) => {
  append(root, "AGENTS.md", "\nRun `scripts/ghost.sh`.\n");
}, "referenced path does not exist: scripts/ghost.sh");

expectFailures("manifest version disagreement", (root) => {
  write(root, "src-tauri/tauri.conf.json", JSON.stringify({ version: "1.0.0" }));
}, "versions disagree");

expectFailures("release notes missing marker", (root) => {
  write(root, `.github/release-notes/v${VERSION}.md`, "Notes without marker\n");
}, "missing required <!-- pipelines --> marker");

console.log("check-context self-test: OK — all 8 deliberate failures detected");
