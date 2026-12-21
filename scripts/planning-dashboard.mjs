#!/usr/bin/env node
// Master dashboard for the 2027 programme (docs/planning/).
//
// Joins three things and writes ONE self-contained page,
// docs/planning/dashboard.html (gitignored — regenerate it, never trust a
// stale copy):
//   - the committed plan: inventory.json and the planning registers;
//   - the live GitHub state: issues of both repositories, the field values
//     on project #3, milestones and the latest release — all through `gh`;
//   - the prompt templates from agent-work-units.md, filled per item.
//
//   unset ARGV0; node scripts/planning-dashboard.mjs              live, local page
//   node scripts/planning-dashboard.mjs --open                      … then open it
//   node scripts/planning-dashboard.mjs --offline                   plan only
//   node scripts/planning-dashboard.mjs --out /tmp/dash.html        another target
//   node scripts/planning-dashboard.mjs --json snap.json            also write the data
//   node scripts/planning-dashboard.mjs --site --from snap.json     the deployed variant
//   node scripts/planning-dashboard.mjs --site --fallback s.json --report r.json   CI
//
// The landing site publishes the page at /planning/ on every deploy (about
// hourly) by running this file in its own job, with only a read-only token
// (`PLANNING_TOKEN`; the default Actions token cannot read project fields).
// Three tiers, each labelled on the page: live board data → a committed data
// snapshot (`--fallback`, with its own date) → the plan's planned statuses
// (`--offline`). `--report` writes `{mode, …}` so a workflow can log which
// tier it got without parsing prose.
//
// No dependencies. Every GitHub read is optional: when one fails (rate
// limit, no sign-in) the page is still written and says so.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");
const PLAN = path.join(ROOT, "docs", "planning");
const APP = "auxfix/winch";
const SITE = "auxfix/winch-site";
const PROJECT_URL = "https://github.com/users/auxfix/projects/3/";

const argv = process.argv.slice(2);
const flag = (name) => argv.includes(name);
const opt = (name, fallback = null) => {
  const i = argv.indexOf(name);
  return i >= 0 && argv[i + 1] && !argv[i + 1].startsWith("--") ? argv[i + 1] : fallback;
};
const OFFLINE = flag("--offline");
const OPEN = flag("--open");
const SITE_MODE = flag("--site"); // the variant published on the landing site
const FROM = opt("--from"); // render this data snapshot instead of reading GitHub
const FALLBACK = opt("--fallback"); // data snapshot used when live mode is impossible
const JSON_OUT = opt("--json"); // also write the data snapshot here
const REPORT = opt("--report"); // machine-readable result for a workflow
const OUT = path.resolve(opt("--out", path.join(PLAN, "dashboard.html")));

// ---------- GitHub (all optional) ----------
const env = { ...process.env };
delete env.ARGV0; // exported by some agent shells; it breaks the Volta shim that runs gh
function gh(args) {
  const r = spawnSync("gh", args, { env, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, timeout: 120000 });
  if (r.error || r.status !== 0) throw new Error(String(r.stderr || r.error || `gh exited ${r.status}`).trim());
  return r.stdout;
}
const rest = (p) => JSON.parse(gh(["api", p]));
function gql(query, variables) {
  const file = path.join(os.tmpdir(), `winch-dashboard-${process.pid}.json`);
  fs.writeFileSync(file, JSON.stringify({ query, variables }));
  try {
    const d = JSON.parse(gh(["api", "graphql", "--input", file]));
    if (d.errors) throw new Error(d.errors.map((e) => e.message).join("; "));
    return d.data;
  } finally {
    fs.rmSync(file, { force: true });
  }
}
const sources = {};
function attempt(name, fn) {
  if (OFFLINE || FROM) { sources[name] = "offline"; return null; }
  try {
    const value = fn();
    sources[name] = "ok";
    return value;
  } catch (e) {
    sources[name] = `failed (${String(e.message || e).split("\n")[0].slice(0, 90)})`;
    return null;
  }
}
function fetchIssues(repo) {
  const out = [];
  for (let page = 1; page <= 10; page++) {
    const chunk = rest(`repos/${repo}/issues?state=all&per_page=100&page=${page}`);
    out.push(...chunk);
    if (chunk.length < 100) break;
  }
  return out.filter((i) => !i.pull_request);
}
function fetchProject() {
  const query = `query($end:String){ user(login:"auxfix"){ projectV2(number:3){ items(first:100, after:$end){
    pageInfo{ hasNextPage endCursor }
    nodes{ id fieldValues(first:30){ nodes{
      ... on ProjectV2ItemFieldSingleSelectValue{ name field{ ... on ProjectV2FieldCommon{ name } } }
      ... on ProjectV2ItemFieldNumberValue{ number field{ ... on ProjectV2FieldCommon{ name } } }
      ... on ProjectV2ItemFieldTextValue{ text field{ ... on ProjectV2FieldCommon{ name } } } } }
    content{ ... on Issue{ number state repository{ nameWithOwner } } ... on DraftIssue{ title } } } } } } }`;
  const out = new Map();
  let cursor = null;
  for (let page = 0; page < 5; page++) {
    const conn = gql(query, { end: cursor }).user.projectV2.items;
    for (const n of conn.nodes) {
      const fields = {};
      for (const fv of n.fieldValues.nodes) {
        if (fv.field?.name) fields[fv.field.name] = fv.name ?? fv.text ?? fv.number;
      }
      const c = n.content || {};
      out.set(c.repository ? `${c.repository.nameWithOwner}#${c.number}` : `draft:${n.id}`, { fields, state: c.state ?? null, title: c.title ?? null });
    }
    if (!conn.pageInfo.hasNextPage) break;
    cursor = conn.pageInfo.endCursor;
  }
  return out;
}

// ---------- markdown helpers ----------
const readPlan = (name) => {
  const p = path.join(PLAN, name);
  if (!fs.existsSync(p)) throw new Error(`missing ${path.relative(ROOT, p)} — render the planning docs first`);
  return fs.readFileSync(p, "utf8");
};
const cells = (line) => line.replace(/^\|/, "").replace(/\|\s*$/, "").split("|").map((s) => s.trim());
// Rows of the first table under a heading, keyed by the table's header names.
function tableUnder(text, headingRe) {
  const lines = text.split(/\r?\n/);
  const h = lines.findIndex((l) => headingRe.test(l));
  if (h < 0) return [];
  let i = h + 1;
  while (i < lines.length && !lines[i].startsWith("|")) i++;
  if (i >= lines.length) return [];
  const head = cells(lines[i]);
  const rows = [];
  for (let j = i + 2; j < lines.length && lines[j].startsWith("|"); j++) {
    const c = cells(lines[j]);
    rows.push(Object.fromEntries(head.map((k, n) => [k, c[n] ?? ""])));
  }
  return rows;
}
const issueRefs = (cell) => [...String(cell).matchAll(/\]\(https:\/\/github\.com\/([^/)\s]+\/[^/)\s]+)\/issues\/(\d+)\)/g)]
  .map((m) => ({ site: m[1] === SITE, number: Number(m[2]) }));
function promptAfter(text, heading) {
  const i = text.indexOf(heading);
  if (i < 0) return "";
  const m = text.slice(i).match(/```text\n([\s\S]*?)```/);
  return m ? m[1].trim() : "";
}

function buildData() {
// ---------- the committed plan ----------
const inventory = JSON.parse(readPlan("inventory.json"));
const unitsMd = readPlan("agent-work-units.md");
const boardMd = readPlan("project-board.md");
const units = tableUnder(unitsMd, /^## First ten executable units/).map((r) => {
  const prereq = r.Prerequisites || "";
  return {
    rank: Number(r["#"]), name: r.Unit || "", issues: issueRefs(r.Issues), mode: r.Mode || "", why: r["Why here"] || "",
    prereq, owner: r["Owner involvement"] || "", soft: /preferred/i.test(prereq),
    prereqUnits: [...prereq.matchAll(/units?\s+(\d+)(?:–(\d+))?/gi)]
      .flatMap((m) => { const a = Number(m[1]); const b = m[2] ? Number(m[2]) : a; return Array.from({ length: b - a + 1 }, (_, k) => a + k); }),
  };
}).filter((u) => u.rank > 0 && u.issues.length);

const decisions = tableUnder(readPlan("decision-register.md"), /^## Owner decisions \(open\)/).map((r) => ({
  id: r["#"] || "", title: r.Decision || "", kind: r.Type || "",
  options: (r.Alternatives || "").split(";").map((s) => s.trim()).filter(Boolean),
  recommended: r["Recommended default"] || "", delay: r["If left undecided"] || "", when: r["Needed by"] || "", issues: issueRefs(r.Issue),
})).filter((d) => d.id);

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const now = new Date();
const today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
function monthDate(when) {
  const m = new RegExp(`^(${MONTHS.join("|")})\\s+(\\d{4})$`).exec(String(when).replace(/\*/g, "").trim());
  return m ? `${m[2]}-${String(MONTHS.indexOf(m[1]) + 1).padStart(2, "0")}-01` : null;
}
const daysUntil = (date) => Math.round((Date.parse(`${date}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 864e5);

const risks = tableUnder(readPlan("risk-register.md"), /^# Risk register/).map((r) => ({
  id: r.ID, risk: r.Risk || "", confidence: r.Confidence || "", impact: r.Impact || "", status: r.Status || "",
  issues: issueRefs(r["Mitigation / issue"]), when: (r["Date it matters"] || "").replace(/\*/g, ""), date: monthDate(r["Date it matters"]),
})).filter((r) => r.id).map((r) => ({ ...r, days: r.date ? daysUntil(r.date) : null }));

const releases = tableUnder(readPlan("release-policy.md"), /^## Release train/).map((r) => ({
  version: r.Milestone || "", theme: r.Theme || "", outcome: r.Outcome || "", commitment: r.Commitment || "",
  issue: issueRefs(r["Tracking issue"])[0] || null,
})).filter((r) => r.version);

const fieldRows = tableUnder(boardMd, /^## Fields/);
const priorityCell = fieldRows.find((r) => r.Field === "Priority")?.Use || "";
const priorities = [...priorityCell.split("·").map((s) => s.trim()).map((s) => {
  const m = /^`?(P\d)`?\s*(.*)$/.exec(s);
  return m ? { code: m[1], text: m[2] } : null;
})].filter(Boolean);
const statuses = tableUnder(boardMd, /^## Statuses/).map((r) => ({ status: r.Status, meaning: r.Meaning }));
const wipRow = (stage) => Number(tableUnder(boardMd, /^## Work-in-progress limits/).find((r) => r.Stage === stage)?.Limit || 0);
const wip = {
  implementation: wipRow("Active implementation packages"), discovery: wipRow("Active discovery packages"),
  review: wipRow("Review"), verification: wipRow("Verification"),
};
const prompts = {
  single: promptAfter(unitsMd, "### Single issue"),
  combined: promptAfter(unitsMd, "### Combined unit"),
  investigation: promptAfter(unitsMd, "### Investigation / decision"),
  verification: promptAfter(unitsMd, "### Verification only"),
};

const QUEUES = {
  Q0: ["Q0 — Immediate continuity", "Dec 2026 – Jan 2027", "2026-12-01", "2027-01-31"],
  Q1: ["Q1 — Stabilise the foundation", "Jan – Feb 2027", "2027-01-01", "2027-02-28"],
  Q2: ["Q2 — Architecture and maintainability", "Feb – Apr 2027", "2027-02-01", "2027-04-30"],
  Q3: ["Q3 — Public readiness", "Apr – Jun 2027", "2027-04-01", "2027-06-30"],
  Q4: ["Q4 — Product growth", "Jun – Sep 2027", "2027-06-01", "2027-09-30"],
  Q5: ["Q5 — Expansion and optimisation", "Sep – Nov 2027", "2027-09-01", "2027-11-30"],
  Q6: ["Q6 — Annual hardening", "Nov – Dec 2027", "2027-11-01", "2027-12-31"],
  Backlog: ["Backlog — unscheduled", "no date", null, null],
  Conditional: ["Conditional — external dependency", "no automatic date", null, null],
};

// ---------- live GitHub state ----------
const issues = attempt("issues", () => ({ app: fetchIssues(APP), site: fetchIssues(SITE) }));
const project = attempt("project fields", fetchProject);
const milestones = attempt("milestones", () => rest(`repos/${APP}/milestones?state=all&per_page=100`).map((m) => ({
  title: m.title, state: m.state, dueOn: m.due_on ? m.due_on.slice(0, 10) : null, open: m.open_issues, closed: m.closed_issues,
})));
const latest = attempt("latest release", () => {
  const r = rest(`repos/${APP}/releases/latest`);
  return { tag: r.tag_name, date: (r.published_at || "").slice(0, 10), url: r.html_url };
});
const rate = attempt("rate limit", () => {
  const r = rest("rate_limit").resources;
  return { core: r.core.remaining, graphql: r.graphql.remaining };
});

const liveByKey = new Map();
for (const [k, list] of Object.entries(issues || {})) {
  for (const i of list) liveByKey.set(`${k === "app" ? APP : SITE}#${i.number}`, i);
}

// ---------- merge plan and live state ----------
const items = inventory.items.map((p) => {
  const key = `${p.repository}#${p.issue}`;
  const li = liveByKey.get(key) || null;
  const board = project?.get(key) || null;
  const requires = p.requires ? p.requires.split(";").map((s) => s.trim()).filter(Boolean) : [];
  const drift = [];
  if (board) {
    for (const [name, want] of [["Priority", p.priority], ["Queue", p.queue], ["Size", p.size], ["Risk", p.risk], ["Decision Required", p.decision], ["Verification", p.verification]]) {
      if (board.fields[name] !== undefined && board.fields[name] !== want) drift.push(name);
    }
  }
  return {
    id: p.work_id, site: p.repository === SITE, number: p.issue, url: p.url,
    title: li?.title || p.title, type: p.type.replace(/^type:/, ""),
    labels: li ? li.labels.map((l) => l.name) : p.labels.split(" ").filter(Boolean),
    state: li?.state || null, closedAt: li?.closed_at || null, updatedAt: li?.updated_at || null,
    live: Boolean(board?.fields.Status), planStatus: p.status,
    status: board?.fields.Status || (li?.state === "closed" ? "Done" : p.status),
    milestone: li?.milestone?.title || p.milestone, drift,
    pri: p.priority, queue: p.queue, order: p.order, size: p.size, risk: p.risk, decision: p.decision,
    ver: p.verification, wp: p.work_package, run: p.run_group, bundle: p.bundle, parent: p.parent, requires, gate: p.human_gate,
  };
});
// "#25" in the inventory means the plan item with that issue number.
for (const i of items) {
  if (/^#\d+$/.test(i.parent)) i.parent = items.find((x) => !x.site && String(x.number) === i.parent.slice(1))?.id || "";
}
const plannedKeys = new Set(inventory.items.map((p) => `${p.repository}#${p.issue}`));
const urlOf = (site, number) => `https://github.com/${site ? SITE : APP}/issues/${number}`;
const unplanned = [...liveByKey].filter(([k, i]) => i.state === "open" && !plannedKeys.has(k)).map(([k, i]) => ({
  site: k.startsWith(SITE), number: i.number, title: i.title, url: i.html_url, created: (i.created_at || "").slice(0, 10), labels: i.labels.map((l) => l.name),
})).sort((a, b) => a.created.localeCompare(b.created));
// Board items that the 2027 plan does not cover: the closed historical ones
// are only counted, the open ones are listed (they need a work id or a decision).
const offPlanAll = project ? [...project].filter(([k]) => !k.startsWith("draft:") && !plannedKeys.has(k)).map(([k, v]) => ({
  site: k.startsWith(SITE), number: Number(k.split("#")[1]), title: v.title || liveByKey.get(k)?.title || "(issue)", status: v.fields.Status || "no status",
  closed: v.state === "closed" || v.fields.Status === "Done", url: `https://github.com/${k.split("#")[0]}/issues/${k.split("#")[1]}`,
})) : [];
const offPlan = offPlanAll.filter((o) => !o.closed);

const failed = Object.entries(sources).filter(([, v]) => v.startsWith("failed")).map(([k]) => k);
const anyLive = Object.values(sources).includes("ok");
const mode = OFFLINE || !anyLive ? "offline" : failed.length ? "partial" : "live";
const dated = risks.filter((r) => r.date && r.days !== null).sort((a, b) => a.days - b.days)
  .map((r) => ({ id: r.id, label: r.risk.split(";")[0].trim(), when: r.when, days: r.days }));

const data = {
  generated: { iso: now.toISOString(), date: today, local: now.toLocaleString("en-GB", { dateStyle: "medium", timeStyle: "short" }) },
  mode, sources, failed, items, units, decisions, risks, dated, releases, milestones: milestones || [], wip, statuses, priorities, prompts, unplanned, offPlan, offPlanClosed: offPlanAll.length - offPlan.length,
  meta: {
    projectUrl: PROJECT_URL, appUrl: `https://github.com/${APP}`, siteUrl: `https://github.com/${SITE}`,
    regen: "unset ARGV0; node scripts/planning-dashboard.mjs", queues: QUEUES, statuses: statuses.map((s) => s.status),
    latestRelease: latest || null, rate: rate || null, projectRead: Boolean(project),
  },
};

  return data;
}

// The deployed variant: docs link to the repository, local-only parts are hidden.
function applySite(data) {
  data.meta.site = true;
  data.meta.landing = "https://auxfix.github.io/winch-site/";
  data.meta.docsBase = `https://github.com/${APP}/blob/main/docs/planning/`;
  return data;
}

// ---------- data: live, snapshot or plan ----------
let data;
if (FROM) {
  data = JSON.parse(fs.readFileSync(FROM, "utf8"));
  data.mode = "snapshot";
  data.snapshotOf = data.generated;
  data.sources = { source: `snapshot file ${path.basename(FROM)}` };
} else {
  data = buildData();
  if (JSON_OUT) {
    fs.mkdirSync(path.dirname(path.resolve(JSON_OUT)), { recursive: true });
    fs.writeFileSync(JSON_OUT, JSON.stringify(data, null, 1) + "\n");
  }
  // A real snapshot beats the plan's planned statuses whenever the board could not be read.
  if (data.mode !== "live" && FALLBACK && fs.existsSync(FALLBACK)) {
    const snap = JSON.parse(fs.readFileSync(FALLBACK, "utf8"));
    if (snap?.items?.length) {
      snap.snapshotOf = snap.generated;
      snap.mode = "snapshot";
      snap.sources = { source: `committed snapshot ${path.basename(FALLBACK)}` };
      data = snap;
    }
  }
}
if (SITE_MODE) applySite(data);
const liveStatuses = data.items.filter((i) => i.live).length;

// ---------- the page ----------
const css = fs.readFileSync(path.join(HERE, "planning-dashboard", "style.css"), "utf8");
const appJs = fs.readFileSync(path.join(HERE, "planning-dashboard", "app.js"), "utf8");
const json = JSON.stringify(data).replace(/</g, "\\u003c").replace(/\u2028/g, "\\u2028").replace(/\u2029/g, "\\u2029");
// Theme before first paint: ?theme=dark|light in the URL wins, then the saved
// choice (the Theme button), then the system preference.
const theme = `(function(){try{var m=location.search.match(/theme=(dark|light)/);var t=m?m[1]:localStorage.getItem("winch-dash-theme");if(t!=="light"&&t!=="dark"){t=window.matchMedia&&window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light"}document.documentElement.setAttribute("data-theme",t)}catch(e){}})();`;
const html = `<!doctype html>
<html lang="en" data-theme="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${data.meta.site ? 'Winch — development status' : 'Winch — 2027 programme · master dashboard'}</title>
<meta name="color-scheme" content="light dark">
<script>${theme}</script>
<style>${css}</style>
</head>
<body>
<div id="app"></div>
<noscript><p style="padding:24px;font-family:sans-serif">The dashboard renders with JavaScript. ${data.meta.site ? 'It is rebuilt on every deploy of the site.' : 'Regenerate it with <code>' + data.meta.regen + '</code>.'}</p></noscript>
<script type="application/json" id="plan-data">${json}</script>
<script>${appJs}</script>
</body>
</html>
`;
fs.mkdirSync(path.dirname(OUT), { recursive: true });
fs.writeFileSync(OUT, html);
if (REPORT) {
  fs.mkdirSync(path.dirname(path.resolve(REPORT)), { recursive: true });
  fs.writeFileSync(REPORT, JSON.stringify({ mode: data.mode, generated: data.generated.iso, snapshotOf: data.snapshotOf?.iso || null,
    items: data.items.length, liveStatuses, out: OUT }, null, 1) + "\n");
}
console.log(`dashboard written: ${OUT}`);
if (!SITE) console.log(`  open: file://${OUT}`);
console.log(`  mode ${data.mode} · ${data.items.length} planned items (${liveStatuses} statuses read from the board) · ${data.units.length} ranked units · ${data.decisions.length} decisions · ${data.risks.length} risks`);
for (const [k, v] of Object.entries(data.sources)) console.log(`  ${k}: ${v}`);
if (OPEN) {
  const url = `file://${OUT}`;
  const [cmd, args] = process.platform === "darwin" ? ["open", [url]]
    : process.platform === "win32" ? ["cmd", ["/c", "start", "", url]]
      : ["xdg-open", [url]];
  const r = spawnSync(cmd, args, { env, stdio: "ignore" });
  if (r.error || r.status !== 0) console.log("  could not open a browser automatically — open the file URL above");
}
