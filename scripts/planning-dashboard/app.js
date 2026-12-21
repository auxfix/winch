/* Master dashboard — client side. Everything it shows is embedded by
   scripts/planning-dashboard.mjs; the page itself fetches nothing. */
(() => {
  "use strict";
  const D = JSON.parse(document.getElementById("plan-data").textContent);
  const STATUSES = D.meta.statuses;
  const ACTIVE = ["In Progress", "Review", "Verification"];
  const QORDER = Object.keys(D.meta.queues);
  const byId = new Map(D.items.map((i) => [i.id, i]));
  const work = D.items.filter((i) => i.type !== "epic");
  const epics = D.items.filter((i) => i.type === "epic");

  const esc = (v) => String(v ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  const slug = (v) => String(v).replace(/[^a-zA-Z0-9]+/g, "-");
  const pct = (n, d) => (d ? Math.round((n / d) * 100) : 0);
  const md = (cell) => esc(cell)
    .replace(/\[([^\]]*)\]\((https:\/\/github\.com\/[^)\s]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>')
    .replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>")
    .replace(/`([^`]+)`/g, "<code>$1</code>");
  const daysSince = (iso) => Math.floor((Date.parse(D.generated.iso) - Date.parse(iso)) / 864e5);
  const byQueue = (a, b) => QORDER.indexOf(a.queue) - QORDER.indexOf(b.queue) || a.pri.localeCompare(b.pri) || a.order - b.order || a.number - b.number;
  const isDone = (i) => i.status === "Done";
  const isActive = (i) => ACTIVE.includes(i.status);
  const find = (r) => D.items.find((i) => i.site === r.site && i.number === r.number);
  const unmet = (i) => i.requires.filter((r) => !byId.get(r) || !isDone(byId.get(r)));
  const openDecisions = () => D.decisions.filter((d) => !d.issues.map(find).filter(Boolean).every(isDone) || !d.issues.length);

  function gate(i) {
    if (i.decision === "Owner") {
      const ids = D.decisions.filter((d) => d.issues.some((r) => !r.site && !i.site && r.number === i.number)).map((d) => d.id);
      return `owner decision ${ids.length ? ids.join(", ") : "(on the issue)"}`;
    }
    if (i.decision !== "None") return `${i.decision.toLowerCase()} approval`;
    return i.gate || "";
  }
  function nextStep(i) {
    if (isDone(i)) return "done";
    if (i.status === "Blocked") return "blocked";
    if (isActive(i)) return i.status === "In Progress" ? "being worked on" : i.status.toLowerCase();
    const u = unmet(i);
    if (u.length) return `waits for ${u.join(", ")}`;
    if (i.status === "Ready") return gate(i) ? `needs ${gate(i)}` : "ready";
    return i.status.toLowerCase();
  }

  // ---------- small pieces ----------
  const chip = (s) => `<span class="chip st-${slug(s)}">${esc(s)}</span>`;
  const priTag = (p) => `<span class="pri p-${esc(p)}">${esc(p)}</span>`;
  const idTag = (i) => `<a class="id" href="${esc(i.url)}" target="_blank" rel="noopener" title="${esc(i.title)}"><span class="mono">${esc(i.id)}</span><span class="num">${i.site ? "site#" : "#"}${i.number}</span></a>`;
  const bar = (n, d) => `<div class="bar" role="img" aria-label="${pct(n, d)}% complete"><i class="${n && n === d ? "full" : ""}" style="width:${pct(n, d)}%"></i></div>`;
  const copyBtn = (pk, label = "Copy prompt", cls = "") => `<button type="button" class="btn ${cls} act" data-pk="${esc(pk)}" data-act="copy">⧉ ${esc(label)}</button>`;
  const viewBtn = (pk) => `<button type="button" class="btn ghost act" data-pk="${esc(pk)}" data-act="view" aria-label="Show the prompt before copying">View</button>`;
  const row = (i) => `<tr data-q="${esc(i.queue)}" data-s="${slug(i.status)}" data-p="${esc(i.pri)}" data-g="${gate(i) ? "1" : "0"}" data-txt="${esc(`${i.id} ${i.title} ${i.labels.join(" ")}`.toLowerCase())}" class="${isDone(i) ? "done" : ""}">
      <td>${idTag(i)}</td>
      <td class="t"><a href="${esc(i.url)}" target="_blank" rel="noopener">${esc(i.title)}</a>${i.site ? `<span class="tag">site</span>` : ""}${i.live ? "" : `<span class="tag warn" title="Status was not read from the board">planned</span>`}${i.state === "closed" && !isDone(i) ? `<span class="tag" title="Issue closed but not Done on the board">closed</span>` : ""}</td>
      <td>${chip(i.status)}</td><td class="c mono">${esc(i.queue)}</td><td>${priTag(i.pri)}</td><td class="c">${esc(i.size)}</td><td class="c">${esc(i.risk)}</td>
      <td class="g">${esc(nextStep(i))}</td>
      <td class="c">${isDone(i) ? "" : copyBtn(`id:${i.id}`, "Prompt", "sm")}</td></tr>`;
  const table = (items) => `<div class="tblwrap"><table class="tbl"><thead><tr><th>Id</th><th>Title</th><th>Status</th><th>Queue</th><th>Pri</th><th>Size</th><th>Risk</th><th>Next step</th><th></th></tr></thead><tbody>${items.map(row).join("")}</tbody></table></div>`;

  // ---------- prompts ----------
  function singleFor(i, mode) {
    const investigate = /research|decision|investigation/i.test(mode || "") || i.type === "research" || i.type === "decision";
    if (investigate) return D.prompts.investigation.replace("<issue URL>", i.url);
    if (i.status === "Verification") return D.prompts.verification.replace("<issue URL>", i.url);
    return D.prompts.single.replace("<issue URL>", i.url);
  }
  function combined(label, its) {
    const shared = its.length > 0 && its.every((x) => x.bundle && x.bundle === its[0].bundle);
    return D.prompts.combined
      .replace(/<bundle id[^>]*>/, shared ? its[0].bundle : label)
      .replace("<issue URLs>", its.map((x) => `${x.url} — ${x.id}: ${x.title}`).join("\n"));
  }
  const unitItems = (u) => u.issues.map(find).filter(Boolean);
  function promptFor(pk) {
    if (pk.startsWith("unit:")) {
      const u = D.units.find((x) => x.rank === Number(pk.slice(5)));
      const its = u ? unitItems(u) : [];
      if (!its.length) return "";
      return its.length > 1 ? combined(`ad-hoc unit: ${u.name}`, its) : singleFor(its[0], u.mode);
    }
    const i = byId.get(pk.slice(3));
    if (!i) return "";
    if (i.type === "epic") {
      const kids = work.filter((x) => rootOf(x) === i.id);
      return kids.length ? combined(i.title, kids) : singleFor(i);
    }
    return singleFor(i);
  }

  // ---------- hierarchy ----------
  function rootOf(i) {
    let cur = i;
    for (let n = 0; n < 8 && cur.parent && byId.get(cur.parent); n++) cur = byId.get(cur.parent);
    return cur.id;
  }

  // ---------- ranked units ----------
  const unitState = (() => {
    const memo = new Map();
    return function state(u, seen = new Set()) {
      if (memo.has(u.rank)) return memo.get(u.rank);
      seen.add(u.rank);
      let out = "ready";
      const its = unitItems(u);
      if (!its.length) out = "unknown";
      else if (its.every(isDone)) out = "done";
      else if (its.some((i) => i.status === "Blocked")) out = "blocked";
      else if (its.some(isActive)) out = "active";
      else {
        const hard = u.soft ? [] : u.prereqUnits.filter((n) => {
          const p = D.units.find((x) => x.rank === n);
          return !p || (!seen.has(n) && state(p, seen) !== "done");
        });
        if (hard.length || its.some((i) => unmet(i).length)) out = "waiting";
        else if (its.some((i) => i.status === "Ready" && gate(i))) out = "gated";
        else if (!its.every((i) => i.status === "Ready")) out = "notready";
      }
      memo.set(u.rank, out);
      return out;
    };
  })();
  const UNIT_LABEL = { ready: "Ready now", active: "In progress", done: "Done", blocked: "Blocked", waiting: "Waiting", gated: "Needs you", notready: "Not ready yet", unknown: "Unknown" };
  function waitingFor(u) {
    const parts = (u.soft ? [] : u.prereqUnits).filter((n) => {
      const p = D.units.find((x) => x.rank === n);
      return p && unitState(p) !== "done";
    }).map((n) => `unit ${n}`);
    parts.push(...new Set(unitItems(u).flatMap(unmet)));
    return parts.join(", ");
  }
  function unitCard(u) {
    const st = unitState(u);
    const its = unitItems(u);
    const areas = [...new Set(its.flatMap((i) => i.labels.filter((l) => l.startsWith("area:")).map((l) => l.slice(5))))].join(", ");
    const detail = st === "waiting" && waitingFor(u) ? ` · waits for ${esc(waitingFor(u))}`
      : st === "gated" ? ` · ${esc([...new Set(its.map(gate).filter(Boolean))].join("; "))}` : "";
    return `<li class="unit ${st}">
      <div class="rank" aria-hidden="true">${u.rank}</div>
      <div class="main">
        <div class="top">${chip(UNIT_LABEL[st])}<span class="mode">${esc(u.mode)}</span>${u.issues.length > 1 ? `<span class="faint small">${u.issues.length} issues · one coordinated run</span>` : ""}</div>
        <h3>${esc(u.name)}</h3>
        <ul class="issues">${its.map((i) => `<li><span class="mono">${esc(i.id)}</span>${chip(i.status)}<span class="tt"><a href="${esc(i.url)}" target="_blank" rel="noopener">#${i.number}${i.site ? " (site)" : ""} · ${esc(i.title)}</a></span></li>`).join("")}</ul>
        <p class="why">${esc(u.why)}</p>
        <p class="meta"><b>Prerequisites:</b> ${esc(u.prereq)} · <b>Owner:</b> ${esc(u.owner)}${areas ? ` · <b>Touches:</b> ${esc(areas)}` : ""}${detail}</p>
      </div>
      <div class="actions">${st === "done" ? "" : copyBtn(`unit:${u.rank}`, "Copy prompt", st === "ready" ? "primary" : "")}${viewBtn(`unit:${u.rank}`)}</div>
    </li>`;
  }

  // ---------- sections ----------
  function hero() {
    const m = D.mode;
    const S = Boolean(D.meta.site); // the variant published on the landing site
    const badge = m === "live" ? `<span class="mode live">Live board data</span>`
      : m === "snapshot" ? `<span class="mode partial">Snapshot</span>`
        : m === "partial" ? `<span class="mode partial">Partially live</span>` : `<span class="mode offline">Planned values</span>`;
    const note = m === "live"
      ? (S ? "Read from GitHub project #3 while this site was built. The page is rebuilt on every deploy, about hourly." : "Statuses, issue state, milestones and the latest release were read from GitHub when this page was generated.")
      : m === "snapshot"
        ? `Real board data as of ${esc(D.snapshotOf?.local || D.generated.local)}, not refreshed since${S ? " — refreshing it on every deploy needs the PLANNING_TOKEN secret on the site repository" : ""}.`
        : m === "partial"
          ? `Some GitHub reads failed (${esc(D.failed.join(", "))}); affected values fall back to the committed plan and are marked “planned”.`
          : (S ? "GitHub could not be read when this site was built and no snapshot was available: the statuses below are the planned values, not the board." : "No GitHub data was read (--offline, or gh is unavailable): statuses are the planned values from inventory.json.");
    const next = D.dated.length ? D.dated[0] : null;
    const rel = D.meta.latestRelease;
    const doc = (name, label) => `<a class="btn${S ? " ext" : ""}" href="${S ? esc(D.meta.docsBase + name) : name}"${S ? ' target="_blank" rel="noopener"' : ""}>${label}</a>`;
    return `<header class="hero"><div class="wrap">
      <div>
        <div class="eyebrow"><b>Winch</b> · Annual programme 2027 · ${S ? "development status" : "master entry point"}</div>
        <h1>${S ? "Development status" : "Master dashboard"}</h1>
        <p class="sub">${S ? "Every task of the programme and where it stands, rebuilt from the GitHub project on every deploy of this site. The board is the source of truth; this page is its readable view." : "Every task of the programme, where it stands and what to hand to the next agent run. The GitHub project is the source of truth; this page is its readable, regenerated view."}</p>
        ${next ? `<div class="dated"><span class="when ${next.days <= 45 ? "soon" : "mid"}">${next.days >= 0 ? `in ${next.days} day${next.days === 1 ? "" : "s"}` : `${-next.days} days ago`}</span><span><span class="mono">${esc(next.id)}</span> · ${esc(next.label)} · ${esc(next.when)}</span></div>` : ""}
        <div class="herolinks">
          ${S ? `<a class="btn" href="${esc(D.meta.landing)}">← Winch home</a>` : ""}
          <a class="btn ext" href="${esc(D.meta.projectUrl)}" target="_blank" rel="noopener">Project board</a>
          <a class="btn ext" href="${esc(D.meta.appUrl)}" target="_blank" rel="noopener">auxfix/winch</a>
          <a class="btn ext" href="${esc(D.meta.siteUrl)}" target="_blank" rel="noopener">auxfix/winch-site</a>
          ${doc("agent-work-units.md", "Agent work units")}
          ${doc("execution-queues.md", "Execution queues")}
          ${S ? "" : doc("decision-register.md", "Decision register") + doc("risk-register.md", "Risk register")}
          ${doc("README.md", "Planning index")}
        </div>
      </div>
      <div class="stamp">
        ${badge}
        <div class="row"><span>Generated</span><b>${esc(D.generated.local)}</b></div>
        <div class="row"><span>Latest release</span><b>${rel ? `<a href="${esc(rel.url)}" target="_blank" rel="noopener">${esc(rel.tag)}</a> · ${esc(rel.date)}` : "unknown"}</b></div>
        <div class="row"><span>Planned items</span><b>${D.items.length} <span class="faint">(${work.length} work · ${epics.length} initiatives)</span></b></div>
        ${S ? `<div class="row"><span>Source</span><b>${m === "live" ? "GitHub project #3" : m === "snapshot" ? "committed snapshot" : "the committed plan"}</b></div>`
      : `${D.meta.rate ? `<div class="row"><span>GitHub API left</span><b class="mono">${D.meta.rate.core} core · ${D.meta.rate.graphql} GraphQL</b></div>` : ""}
        <div class="row" style="display:block"><span>Regenerate</span><br><code>${esc(D.meta.regen)}</code></div>`}
        <p class="small dim">${note}</p>
      </div>
    </div></header>`;
  }

  function nav() {
    const links = D.meta.site
      ? [["overview", "Overview"], ["start", "Start here"], ["queues", "Queues"], ["initiatives", "Initiatives"], ["releases", "Releases"], ["board", "Status board"], ["all", "All items"], ["legend", "How to use"]]
      : [["overview", "Overview"], ["start", "Start here"], ["queues", "Queues"], ["initiatives", "Initiatives"], ["releases", "Releases"], ["board", "Status board"], ["all", "All items"], ["decisions", "Decisions"], ["risks", "Risks"], ["triage", "Hygiene"], ["legend", "How to use"]];
    return `<nav class="top" aria-label="Sections"><div class="wrap"><span class="brand">Winch</span>${links.map(([id, t]) => `<a href="#${id}">${t}</a>`).join("")}<span class="spacer"></span><button type="button" class="toggle" id="theme">Theme</button></div></nav>`;
  }

  function overview() {
    const c = (f) => work.filter(f).length;
    const done = c(isDone), active = c(isActive);
    const pool = work.filter((i) => i.status === "Ready" && unmet(i).length === 0);
    const readyNow = pool.filter((i) => !gate(i));
    const gated = pool.filter((i) => gate(i));
    const blocked = work.filter((i) => i.status === "Blocked");
    const open = openDecisions();
    const kpi = (label, num, sub, extra = "", cls = "") => `<div class="card kpi ${cls}"><div class="label">${label}</div><div class="num">${num}</div><div class="sub">${sub}</div>${extra}</div>`;
    const rows = STATUSES.map((s) => [s, c((i) => i.status === s)]).filter((r) => r[1]);
    const limit = (name, cur, max) => `<div class="meter ${cur > max ? "over" : ""}"><div class="top"><span>${esc(name)}</span><b>${cur} / ${max}</b></div>${bar(Math.min(cur, max), max)}</div>`;
    return `<section id="overview"><div class="sechead"><h2>Overview</h2><span class="count">${esc(D.generated.date)} · ${D.items.filter((i) => !i.site).length} app issues · ${D.items.filter((i) => i.site).length} website issues</span></div>
      <div class="kpis">
        ${kpi("Done", `${done}<span class="faint" style="font-size:18px"> / ${work.length}</span>`, `${pct(done, work.length)}% of the work items accepted`, bar(done, work.length))}
        ${kpi("In flight", active, `In Progress ${c((i) => i.status === "In Progress")} · Review ${c((i) => i.status === "Review")} · Verification ${c((i) => i.status === "Verification")}`)}
        ${kpi("Ready to spin now", readyNow.length, "no open dependency, no owner gate", "", "hero-kpi")}
        ${kpi("Waiting on you", gated.length, `${open.length} open owner decisions${open.length ? ` (${open.slice(0, 3).map((d) => d.id).join(", ")}${open.length > 3 ? "…" : ""})` : ""}`, "", gated.length ? "alert-kpi" : "")}
        ${kpi("Blocked", blocked.length, blocked.length ? blocked.map((i) => `<a href="${esc(i.url)}" target="_blank" rel="noopener">${esc(i.id)}</a>`).join(", ") : "nothing is blocked")}
        ${kpi("Not yet specified", c((i) => ["Discovery", "Inbox", "Backlog"].includes(i.status)), `Discovery ${c((i) => i.status === "Discovery")} · Backlog ${c((i) => i.status === "Backlog")} · Inbox ${c((i) => i.status === "Inbox")}`)}
      </div>
      <div class="card" style="margin-bottom:12px"><h3>Where the ${work.length} work items are ${D.mode === "offline" ? `<span class="faint" style="font-weight:400">· planned statuses</span>` : ""}</h3>
        <div class="stack" role="img" aria-label="${rows.map(([s, n]) => `${s}: ${n}`).join(", ")}">${rows.map(([s, n]) => `<i class="st-${slug(s)}" style="width:${(n / work.length) * 100}%" title="${esc(s)}: ${n}"></i>`).join("")}</div>
        <div class="legend">${rows.map(([s, n]) => `<span class="lg">${chip(s)}<b>${n}</b><span class="faint">${pct(n, work.length)}%</span></span>`).join("")}</div>
      </div>
      <div class="grid2">
        <div class="card"><h3>Closed per ${CHART.unit}</h3>${closedChart()}</div>
        <div class="card"><h3>Work-in-progress limits</h3><p class="small dim">Issues in each stage against the package limits from project-board.md.</p><div class="meters">
          ${limit("Active implementation packages", c((i) => i.status === "In Progress"), D.wip.implementation)}
          ${limit("Active discovery packages", c((i) => i.status === "Discovery"), D.wip.discovery)}
          ${limit("Review", c((i) => i.status === "Review"), D.wip.review)}
          ${limit("Verification", c((i) => i.status === "Verification"), D.wip.verification)}
        </div></div>
      </div></section>`;
  }

  // ---------- closed-per-week chart ----------
  function chartData() {
    const m = new Map();
    for (const i of D.items) if (i.state === "closed" && i.closedAt) {
      const d = new Date(i.closedAt);
      d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
      const k = d.toISOString().slice(0, 10);
      m.set(k, (m.get(k) || 0) + 1);
    }
    const keys = [...m.keys()].sort();
    if (!keys.length) return { unit: "week", cols: [] };
    // from the first closure to the generation week, so empty weeks stay visible
    const thisMonday = new Date(D.generated.iso);
    thisMonday.setUTCDate(thisMonday.getUTCDate() - ((thisMonday.getUTCDay() + 6) % 7));
    const last = [keys[keys.length - 1], thisMonday.toISOString().slice(0, 10)].sort().pop();
    const cols = [];
    for (let d = new Date(`${keys[0]}T00:00:00Z`); d.toISOString().slice(0, 10) <= last; d = new Date(d.getTime() + 7 * 864e5)) {
      const k = d.toISOString().slice(0, 10);
      cols.push({ k, n: m.get(k) || 0 });
    }
    if (cols.length <= 30) return { unit: "week", cols };
    const byMonth = new Map();
    for (const c of cols) { const k = c.k.slice(0, 7); byMonth.set(k, (byMonth.get(k) || 0) + c.n); }
    return { unit: "month", cols: [...byMonth].map(([k, n]) => ({ k, n })) };
  }
  const CHART = chartData();
  function closedChart() {
    if (!CHART.cols.length) return `<p class="dim small">No closed issue carries a date in this snapshot.</p>`;
    const max = Math.max(1, ...CHART.cols.map((c) => c.n));
    return `<div class="bars">${CHART.cols.map((c) => `<div class="col ${c.n ? "" : "zero"}" title="${esc(c.k)}: ${c.n}"><span>${c.n || ""}</span><i style="height:${Math.max(2, (c.n / max) * 100)}%"></i></div>`).join("")}</div>
      <div class="axis"><span>${esc(CHART.cols[0].k)}</span><span>${esc(CHART.cols[CHART.cols.length - 1].k)}</span></div>`;
  }

  function start() {
    const ready = D.units.filter((u) => unitState(u) === "ready");
    const ranked = new Set(D.units.flatMap((u) => u.issues.map((r) => `${r.site ? "s" : "a"}${r.number}`)));
    const isRanked = (i) => ranked.has(`${i.site ? "s" : "a"}${i.number}`);
    const pool = work.filter((i) => i.status === "Ready" && unmet(i).length === 0 && !isRanked(i));
    const spin = pool.filter((i) => !gate(i)).sort(byQueue);
    const gated = pool.filter((i) => gate(i)).sort(byQueue);
    const waiting = work.filter((i) => i.status === "Ready" && unmet(i).length > 0).sort(byQueue);
    const strip = ready.length
      ? `<div class="ready-strip"><span class="lbl">Ready to spin now:</span>${ready.map((u) => `<button type="button" class="btn act" data-pk="unit:${u.rank}" data-act="copy">⧉ Unit ${u.rank} · ${esc(u.name)}</button>`).join("")}</div>`
      : `<div class="ready-strip none">Nothing can be spun without an owner decision or a finished prerequisite right now — see “Waiting on you” below.</div>`;
    const sub = (title, n) => `<div class="subhead"><h3>${title}</h3><span class="count">${n}</span></div>`;
    const none = () => `<p class="dim small">None.</p>`;
    return `<section id="start"><div class="sechead"><h2>Start here — spin the next agent run</h2><span class="count">ranked units from agent-work-units.md with live board state</span></div>
      <p class="lead">A unit is ready when every issue in it is <b>Ready</b>, its prerequisites are <b>Done</b> and no owner decision gates the first step. “Copy prompt” puts the ready-made assignment on the clipboard; paste it into a new agent session.</p>
      <div class="ritual">
        <div class="step"><span class="n">1</span><div><b>Refresh</b><span class="small dim">${D.meta.site ? "This page is rebuilt on every deploy of the site, about hourly. Between deploys the project board is the source of truth." : `Run <code>${esc(D.meta.regen)}</code> — a stale dashboard is worse than none.`}</span></div></div>
        <div class="step"><span class="n">2</span><div><b>Pick and copy</b><span class="small dim">Take the lowest-ranked ready unit. One unit per agent session; units you run in parallel must not touch the same area.</span></div></div>
        <div class="step"><span class="n">3</span><div><b>Land it</b><span class="small dim">Green pipelines → your merge click → move the issue to Done → regenerate. A merged PR is not a passed desktop test.</span></div></div>
      </div>
      ${strip}
      <ol class="units">${D.units.map(unitCard).join("")}</ol>
      ${sub("More Ready issues outside the ranked ten — same rules, copy a prompt", spin.length)}${spin.length ? table(spin) : none()}
      ${sub("Waiting on you — a decision, a budget or hardware", gated.length)}${gated.length ? table(gated) : none()}
      <details class="fold" ${waiting.length ? "" : "hidden"}><summary>${waiting.length} Ready issue${waiting.length === 1 ? "" : "s"} waiting for a prerequisite</summary>${table(waiting)}</details>
    </section>`;
  }

  function queues() {
    const tile = (q) => {
      const its = work.filter((i) => i.queue === q).sort(byQueue);
      const n = (f) => its.filter(f).length;
      const [name, period, from, to] = D.meta.queues[q];
      const now = from && D.generated.date >= from && D.generated.date <= to;
      return `<div class="card tile ${now ? "now" : ""}"><div class="head"><div><h3>${esc(name)}</h3><div class="period">${esc(period)}${now ? ` · <span class="nowtag">current</span>` : ""}</div></div><span class="frac">${n(isDone)} / ${its.length}</span></div>
        <div class="counts"><span>${chip("Done")} ${n(isDone)}</span><span>${chip("In Progress")} ${n(isActive)}</span><span>${chip("Ready")} ${n((i) => i.status === "Ready")}</span>${n((i) => i.status === "Blocked") ? `<span>${chip("Blocked")} ${n((i) => i.status === "Blocked")}</span>` : ""}</div>
        ${bar(n(isDone), its.length)}
        <details><summary>${its.length} items</summary><ul class="mini">${its.map((i) => `<li>${idTag(i)}<span class="tt"><a href="${esc(i.url)}" target="_blank" rel="noopener">${esc(i.title)}</a></span>${chip(i.status)}</li>`).join("")}</ul></details></div>`;
    };
    return `<section id="queues"><div class="sechead"><h2>Queues — the year at a glance</h2><span class="count">execution waves from annual-programme.md; periods are indicative</span></div>
      <div class="tiles">${QORDER.map(tile).join("")}</div></section>`;
  }

  function initiatives() {
    const card = (e) => {
      const kids = work.filter((i) => rootOf(i) === e.id).sort(byQueue);
      const done = kids.filter(isDone).length;
      const m = e.title.match(/^Initiative:\s*(.+?)\s*\((.+)\)$/);
      return `<div class="card epic"><div class="head"><div><h3>${esc(m ? m[1] : e.title)}</h3><div class="period">${esc(m ? m[2] : "")} · <a href="${esc(e.url)}" target="_blank" rel="noopener">#${e.number}</a></div></div><span class="frac">${done} / ${kids.length}</span></div>
        ${bar(done, kids.length)}
        <div class="kids">${kids.map((i) => `<a class="kid st-${slug(i.status)} ${isDone(i) ? "done" : ""}" href="${esc(i.url)}" target="_blank" rel="noopener" title="${esc(i.title)}"><i></i>${esc(i.id)}</a>`).join("")}</div></div>`;
    };
    return `<section id="initiatives"><div class="sechead"><h2>Initiatives</h2><span class="count">parent issues with everything that rolls up to them</span></div>
      <div class="tiles">${epics.map(card).join("")}</div></section>`;
  }

  function releases() {
    const whenClass = (w) => (/January 2027|v0\.1\.5/.test(w) ? "soon" : /Q[12]\b/.test(w) ? "mid" : "later");
    return `<section id="releases"><div class="sechead"><h2>Release train</h2><span class="count">a planning tool, not a promise — release-policy.md</span></div>
      <div class="tiles">${D.releases.map((r) => {
        const its = work.filter((i) => i.milestone && i.milestone.startsWith(r.version));
        const ms = D.milestones.find((x) => x.title.startsWith(r.version));
        return `<div class="card tile rel"><div class="head"><div class="ver">${esc(r.version)}</div><span class="when ${whenClass(r.commitment)}">${esc(r.commitment)}</span></div>
          <h3 style="margin-top:4px">${esc(r.theme)}</h3><p class="outcome">${esc(r.outcome)}</p>
          ${its.length ? `<div class="counts"><span>${chip("Done")} ${its.filter(isDone).length}</span><span>${chip("In Progress")} ${its.filter(isActive).length}</span><span>${chip("Ready")} ${its.filter((i) => i.status === "Ready").length}</span></div>${bar(its.filter(isDone).length, its.length)}` : `<p class="small dim" style="margin-top:8px">No items carry this milestone yet.</p>`}
          <div class="due">${ms ? `${ms.dueOn ? `Milestone due ${esc(ms.dueOn)} · ` : ""}${ms.open} open · ${ms.closed} closed` : "No milestone yet"}${r.issue ? ` · tracker <a href="${esc(r.issue.url)}" target="_blank" rel="noopener">${r.issue.site ? "site#" : "#"}${r.issue.number}</a>` : ""}</div></div>`;
      }).join("")}</div></section>`;
  }

  function board() {
    return `<section id="board"><div class="sechead"><h2>Status board</h2><span class="count">every planned item by its ${D.mode === "offline" ? "planned" : "current"} status — click a card to open the issue</span></div>
      <div class="board">${STATUSES.map((s) => {
        const its = D.items.filter((i) => i.status === s).sort(byQueue);
        return `<div class="bcol st st-${slug(s)}"><div class="colhead">${chip(s)}<b>${its.length}</b></div>${its.map((i) => `<a class="cardlet ${i.site ? "site" : ""}" href="${esc(i.url)}" target="_blank" rel="noopener"><span class="mono">${esc(i.id)}</span><span class="tt">${esc(i.title)}</span><span class="sub">${esc(i.queue)} · ${esc(i.pri)}${i.type === "epic" ? " · initiative" : ""}${gate(i) ? " · ⚑" : ""}</span></a>`).join("")}</div>`;
      }).join("")}</div></section>`;
  }

  function allItems() {
    const sel = (name, label, opts) => `<select data-f="${name}" aria-label="${label}"><option value="">${label}</option>${opts.map(([v, t]) => `<option value="${esc(v)}">${esc(t)}</option>`).join("")}</select>`;
    return `<section id="all"><div class="sechead"><h2>All items</h2><span class="count">${D.items.length} · the inventory with live status</span></div>
      <div class="filters"><input type="search" data-f="txt" placeholder="Search id, title, label…" aria-label="Search items">
        ${sel("q", "All queues", QORDER.map((q) => [q, q]))}
        ${sel("s", "All statuses", STATUSES.map((s) => [slug(s), s]))}
        ${sel("p", "All priorities", ["P0", "P1", "P2", "P3", "P4"].map((p) => [p, p]))}
        ${sel("g", "Any owner gate", [["0", "No owner gate"], ["1", "Needs the owner"]])}
        <span class="res" id="res"></span></div>
      ${table([...D.items].sort(byQueue))}</section>`;
  }

  function decisions() {
    const whenClass = (w) => (/January 2027|v0\.1\.5/.test(w) ? "soon" : /Q[12]\b/.test(w) ? "mid" : "later");
    return `<section id="decisions"><div class="sechead"><h2>Owner decisions</h2><span class="count">decision-register.md · ${openDecisions().length} open</span></div>
      <p class="lead">Only the owner can take these. An item that waits for one of them appears under “Waiting on you”.</p>
      <div class="tblwrap"><table class="tbl"><thead><tr><th>Id</th><th>Decision</th><th>Kind</th><th>Recommended</th><th>When</th><th>Tracked in</th><th>Cost of delay</th></tr></thead><tbody>
      ${D.decisions.map((d) => {
        const its = d.issues.map(find).filter(Boolean);
        const handled = its.length > 0 && its.every(isDone) && d.issues.length === its.length;
        return `<tr class="${handled ? "done" : ""}"><td class="mono">${esc(d.id)}</td>
          <td class="t"><b>${md(d.title)}</b><details class="opts"><summary>options</summary><ul>${d.options.map((o) => `<li>${esc(o)}</li>`).join("")}</ul></details></td>
          <td class="dim">${md(d.kind)}</td><td class="g">${md(d.recommended)}</td><td><span class="when ${whenClass(d.when)}">${esc(d.when)}</span></td>
          <td>${its.map(idTag).join(" ")}</td><td class="g">${md(d.delay)}</td></tr>`;
      }).join("")}</tbody></table></div></section>`;
  }

  function risks() {
    const cls = (impact) => (/Critical/i.test(impact) ? "crit" : /High/i.test(impact) ? "high" : /Moderate/i.test(impact) ? "mod" : "low");
    return `<section id="risks"><div class="sechead"><h2>Risks</h2><span class="count">risk-register.md · ${D.risks.length}</span></div>
      <div class="tblwrap"><table class="tbl"><thead><tr><th>Id</th><th>Risk</th><th>Impact</th><th>Status</th><th>Mitigation</th><th>Date it matters</th></tr></thead><tbody>
      ${D.risks.map((r) => `<tr><td class="mono">${esc(r.id)}</td><td class="t">${md(r.risk)}<div class="small faint">confidence: ${md(r.confidence)}</div></td>
        <td><span class="impact ${cls(r.impact)}">${esc(r.impact.split("—")[0].trim())}</span></td><td class="dim">${esc(r.status)}</td>
        <td>${r.issues.map(find).filter(Boolean).map((i) => `<div style="margin:2px 0">${idTag(i)} ${chip(i.status)}</div>`).join("")}</td>
        <td>${r.date ? `<span class="when ${r.days <= 45 ? "soon" : "mid"}">${esc(r.when)} · ${r.days >= 0 ? `in ${r.days} d` : `${-r.days} d ago`}</span>` : `<span class="when later">${esc(r.when)}</span>`}</td></tr>`).join("")}
      </tbody></table></div></section>`;
  }

  function triage() {
    const closedNotDone = D.items.filter((i) => i.state === "closed" && !isDone(i));
    const doneStillOpen = D.items.filter((i) => isDone(i) && i.state === "open");
    const drift = D.items.filter((i) => i.live && (i.status !== i.planStatus || i.drift.length));
    const offBoard = D.items.filter((i) => D.meta.projectRead && !i.live);
    const stale = D.items.filter((i) => isActive(i) && i.updatedAt && daysSince(i.updatedAt) >= 7);
    const item = (i) => `<li>${idTag(i)} <a href="${esc(i.url)}" target="_blank" rel="noopener">${esc(i.title)}</a> ${chip(i.status)}</li>`;
    const card = (title, items, render, neutral = true) => `<div class="card ${!items.length ? "ok" : neutral ? "" : "alert-kpi"}"><h3>${title} <span class="faint">(${items.length})</span></h3>${items.length ? `<ul>${items.map(render).join("")}</ul>` : `<p class="dim small" style="margin:8px 0 0">Nothing to do.</p>`}</div>`;
    return `<section id="triage"><div class="sechead"><h2>Board hygiene</h2><span class="count">what does not add up between the plan, the issues and the board</span></div>
      <div class="triage">
        ${card("Open issues that are not in the plan", D.unplanned, (u) => `<li><a class="id" href="${esc(u.url)}" target="_blank" rel="noopener"><span class="num">${u.site ? "site#" : "#"}${u.number}</span></a> <a href="${esc(u.url)}" target="_blank" rel="noopener">${esc(u.title)}</a><div class="small faint">opened ${esc(u.created)}${u.labels.length ? ` · ${esc(u.labels.join(", "))}` : ""}</div></li>`, false)}
        ${card("Not on the project board", offBoard, item)}
        ${card("Board status differs from the plan", drift, (i) => `<li>${idTag(i)} ${chip(i.status)} <span class="small dim">plan: ${esc(i.planStatus)}${i.drift.length ? ` · fields: ${esc(i.drift.join(", "))}` : ""}</span></li>`)}
        ${card("Closed but not Done / Done but still open", [...closedNotDone, ...doneStillOpen], (i) => `<li>${idTag(i)} ${chip(i.status)} <span class="small dim">${i.state}</span></li>`, false)}
        ${card("In flight without an update for 7+ days", stale, (i) => `<li>${idTag(i)} ${chip(i.status)} <span class="small dim">last update ${esc(i.updatedAt.slice(0, 10))}</span></li>`)}
        ${card("Open board items outside the inventory", D.offPlan, (o) => `<li><a class="id" href="${esc(o.url)}" target="_blank" rel="noopener"><span class="num">${o.site ? "site#" : "#"}${o.number}</span></a> ${esc(o.title)} ${chip(o.status)}</li>`)}
        ${D.offPlanClosed ? `<div class="card"><h3>Closed history on the board</h3><p class="dim small" style="margin:8px 0 0">${D.offPlanClosed} closed issues from before the 2027 plan are on the board. They are not part of the programme and need nothing.</p></div>` : ""}
      </div></section>`;
  }

  function legend() {
    return `<section id="legend"><div class="sechead"><h2>How to use this page</h2></div>
      <div class="grid2">
        <div class="card"><h3>Statuses</h3><div class="legend-grid">${D.statuses.map((s) => `<div class="row">${chip(s.status)}<span>${esc(s.meaning)}</span></div>`).join("")}</div>
          <h3 style="margin-top:16px">Priorities</h3><div class="legend-grid">${D.priorities.map((p) => `<div class="row">${priTag(p.code)}<span>${esc(p.text)}</span></div>`).join("")}</div></div>
        <div class="card howto"><h3>Spinning a task</h3><ol>
          <li>${D.meta.site ? "Check the badge at the top: “Live board data” means the statuses were read from GitHub while this site was built; “Snapshot” shows the date of the data." : `Regenerate this page: <code>${esc(D.meta.regen)}</code>. Check the badge — “Live board data” means the statuses are real.`}</li>
          <li>Open <a href="#start">Start here</a> and take the lowest-ranked <b>Ready now</b> unit, or a Ready issue from “More Ready issues”.</li>
          <li>Press <b>Copy prompt</b> and paste it into a new agent session — the prompt already names the issue and the rules.</li>
          <li>The agent works on a branch, opens a pull request and records evidence on the issue. You merge; nothing lands on <code>main</code> otherwise.</li>
          <li>Move the issue <code>Ready → In Progress → Review → Verification → Done</code> as it really moves, then regenerate.</li></ol>
          <h3 style="margin-top:16px">Rules every run keeps</h3><ul class="small dim" style="padding-left:18px;margin:6px 0 0">
          <li>One unit per session; a bundle is not permission to close every member when one branch merges.</li>
          <li>No pushing to <code>main</code>, no releases, no new services or dependencies without the owner.</li>
          <li>Permanent boundaries: nothing around DRM, no platform passwords, no telemetry, local-first.</li>
          <li>When the plan changes, change the issue and the board first; this page only reflects them.</li></ul></div>
      </div></section>`;
  }

  function footer() {
    if (D.meta.site) return `<footer class="page">Built ${esc(D.generated.local)} from the application repository's plan and GitHub project #3. The page is static: nothing is fetched by your browser and there is no analytics on it. <a href="${esc(D.meta.landing)}">Back to the Winch site</a> · <a href="${esc(D.meta.docsBase)}README.md" target="_blank" rel="noopener">How the programme is organised</a>.</footer>`;
    return `<footer class="page">Generated ${esc(D.generated.local)} (${esc(D.generated.iso)}) from <code>docs/planning/inventory.json</code>, the planning registers and GitHub (project #3, ${esc(D.meta.app)}, ${esc(D.meta.site)}). Sources: ${esc(Object.entries(D.sources).map(([k, v]) => `${k}: ${v}`).join(" · "))}. The board is authoritative.</footer>`;
  }

  document.getElementById("app").innerHTML = hero() + nav() + `<main class="wrap">` + overview() + start() + queues() + initiatives() + releases() + board() + allItems() + (D.meta.site ? "" : decisions() + risks() + triage()) + legend() + `</main>` + footer()
    + `<dialog id="dlg"><div class="bar-top"><b id="dlg-title"></b><span><button type="button" class="btn primary" id="dlg-copy">Copy</button> <button type="button" class="btn" id="dlg-close">Close</button></span></div><pre id="dlg-text"></pre></dialog><div id="toast" role="status" hidden></div>`;

  // ---------- interactions ----------
  let timer;
  function toast(msg) {
    const t = document.getElementById("toast");
    t.textContent = msg;
    t.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { t.hidden = true; }, 3200);
  }
  async function copyText(text) {
    try { await navigator.clipboard.writeText(text); return true; }
    catch {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.cssText = "position:fixed;opacity:0";
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand("copy");
      ta.remove();
      return ok;
    }
  }
  const dlg = document.getElementById("dlg");
  function show(title, text) {
    document.getElementById("dlg-title").textContent = title;
    document.getElementById("dlg-text").textContent = text;
    dlg.dataset.text = text;
    dlg.showModal();
  }
  document.getElementById("dlg-close").addEventListener("click", () => dlg.close());
  document.getElementById("dlg-copy").addEventListener("click", async () => { if (await copyText(dlg.dataset.text)) toast("Prompt copied — paste it into a new agent session"); });
  dlg.addEventListener("click", (e) => { if (e.target === dlg) dlg.close(); });

  document.addEventListener("click", async (e) => {
    const b = e.target.closest(".act");
    if (!b) return;
    const text = promptFor(b.dataset.pk);
    if (!text) return toast("No prompt for this item");
    if (b.dataset.act === "view") return show(`Prompt · ${b.dataset.pk.startsWith("unit:") ? `unit ${b.dataset.pk.slice(5)}` : b.dataset.pk.slice(3)}`, text);
    if (await copyText(text)) toast("Prompt copied — paste it into a new agent session");
    else show("Copy failed — select and copy the prompt", text);
  });

  document.getElementById("theme").addEventListener("click", () => {
    const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    try { localStorage.setItem("winch-dash-theme", next); } catch { /* no storage: the choice lasts for this page */ }
  });

  const filters = [...document.querySelectorAll("[data-f]")];
  filters.forEach((x) => x.addEventListener("input", () => {
    const f = Object.fromEntries(filters.map((y) => [y.dataset.f, y.value]));
    let shown = 0;
    for (const tr of document.querySelectorAll("#all tbody tr")) {
      const ok = (!f.q || tr.dataset.q === f.q) && (!f.s || tr.dataset.s === f.s) && (!f.p || tr.dataset.p === f.p) && (!f.g || tr.dataset.g === f.g)
        && (!f.txt || tr.dataset.txt.includes(f.txt.toLowerCase()));
      tr.hidden = !ok;
      if (ok) shown++;
    }
    document.getElementById("res").textContent = `${shown} of ${D.items.length}`;
  }));
})();
