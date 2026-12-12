// Builds the schema-1 release manifest (assignment R-5, R-6) from the
// verified artifacts in dist/ plus the release notes' front matter.
//
// Plain node 22, no dependencies. Two entry points:
//   node scripts/release-manifest.mjs front <notes.md> <out.json>
//       — parses the YAML-ish front-matter block of the hand-written notes
//         into JSON (title, highlights, requirements, screenshots).
//   node scripts/release-manifest.mjs build --dist D --repo R --tag T ...
//       — collects name/bytes/sha256 from the real files (never typed),
//         merges the release into the previous manifest from the `releases`
//         branch (idempotent: replaces only its own tag), validates the
//         result against the same rules the landing uses, and writes
//         latest.json (all releases, newest first) + releases.json (last 20).
//
// The universal macOS DMG counts as both architectures; the landing schema
// types `arch` as a free string, so it is recorded as `x86_64` with an
// `archNote` saying it is a universal (x86_64 + arm64) binary.

import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, statSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const KINDS = ['appimage', 'deb', 'nsis', 'dmg'];
const OS_NAMES = ['linux', 'windows', 'macos'];
const MAX_RELEASES = 20;

// ---------------------------------------------------------------------------
// front matter — a deliberately small YAML-ish subset: maps, lists of
// scalars, lists of one-level maps, one nested map. Enough for
// title/highlights/requirements/screenshots, nothing more.
// ---------------------------------------------------------------------------

/** Splits `---`-delimited front matter from the rest. */
export function parseFrontMatter(text) {
  const lines = text.split('\n');
  if (lines[0]?.trim() !== '---') return { front: {}, body: text, hasFront: false };
  let end = -1;
  for (let i = 1; i < lines.length; i++) {
    if (lines[i].trim() === '---') { end = i; break; }
  }
  if (end === -1) return { front: {}, body: text, hasFront: false };
  return {
    front: parseFrontBlock(lines.slice(1, end)),
    body: lines.slice(end + 1).join('\n').replace(/^\n/, ''),
    hasFront: true,
  };
}

function unquote(v) {
  const t = v.trim();
  if ((t.startsWith('"') && t.endsWith('"')) || (t.startsWith("'") && t.endsWith("'")))
    return t.slice(1, -1);
  return t;
}

function parseValue(raw) {
  const t = raw.trim();
  if (/^(true|false)$/.test(t)) return t === 'true';
  if (/^-?\d+$/.test(t)) return Number(t);
  return unquote(t);
}

function parseFrontBlock(lines) {
  const root = {};
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim() || line.trim().startsWith('#')) { i++; continue; }
    const m = /^(\s*)([\w-]+)\s*:(.*)$/.exec(line);
    if (!m) throw new Error(`front matter: cannot parse line: ${JSON.stringify(line)}`);
    const [, indent, key, rest] = m;
    const width = indent.length;
    i++;
    if (rest.trim() !== '') { root[key] = parseValue(rest); continue; }
    // block value: consume deeper-indented lines
    const block = [];
    while (i < lines.length) {
      const l = lines[i];
      if (!l.trim()) { block.push(l); i++; continue; }
      const li = /^\s*/.exec(l)[0].length;
      if (li <= width) break;
      block.push(l);
      i++;
    }
    while (block.length && !block[block.length - 1].trim()) block.pop();
    root[key] = parseFrontBlockValue(block, width);
  }
  return root;
}

function parseFrontBlockValue(block, parentWidth) {
  const items = block.filter((l) => l.trim());
  if (items.length === 0) return [];
  if (/^\s*-\s/.test(items[0])) {
    // list: scalars (- x) or one-level maps (- key: v)
    const list = [];
    let i = 0;
    while (i < items.length) {
      const first = /^(\s*)-\s+(.*)$/.exec(items[i]);
      if (!first) throw new Error(`front matter: bad list item: ${JSON.stringify(items[i])}`);
      // `- key: value` is a one-level map; a scalar that merely contains a
      // colon ("A queue: pause, resume") stays a scalar
      if (/^[\w-]+\s*:/.test(first[2])) {
        const entry = {};
        const baseIndent = first[1].length;
        const kv = /^([\w-]+)\s*:\s*(.*)$/.exec(first[2]);
        entry[kv[1]] = parseValue(kv[2]);
        i++;
        while (i < items.length) {
          const sub = new RegExp(`^\\s{${baseIndent + 2},}([\\w-]+)\\s*:\\s*(.*)$`).exec(items[i]);
          if (!sub) break;
          entry[sub[1]] = parseValue(sub[2]);
          i++;
        }
        list.push(entry);
      } else {
        list.push(parseValue(first[2]));
        i++;
      }
    }
    return list;
  }
  return parseFrontBlock(items); // nested map (requirements)
}

// ---------------------------------------------------------------------------
// artifacts — name, bytes and sha256 always read from the real files
// ---------------------------------------------------------------------------

/** Maps an artifact file name to its target system, kind and arch. */
export function classifyArtifact(name) {
  const n = name.toLowerCase();
  const arches = [...n.matchAll(/(x86_64|x64|amd64|arm64|aarch64|universal)/g)].map((m) => m[1]);
  let arch = 'x86_64';
  if (arches.some((a) => a === 'arm64' || a === 'aarch64')) arch = 'aarch64';
  const universal =
    arches.includes('universal') ||
    (n.endsWith('.dmg') && !arches.some((a) => a === 'arm64' || a === 'aarch64' || a === 'x64' || a === 'x86_64' || a === 'amd64'));
  if (n.endsWith('.appimage')) return { os: 'linux', kind: 'appimage', arch, universal: false };
  if (n.endsWith('.deb')) return { os: 'linux', kind: 'deb', arch, universal: false };
  if (n.endsWith('-setup.exe') || n.endsWith('.exe')) return { os: 'windows', kind: 'nsis', arch, universal: false };
  if (n.endsWith('.dmg')) return { os: 'macos', kind: 'dmg', arch, universal };
  return null;
}

function sha256File(path) {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

/**
 * Collects the four installers from dist/ (already verified and flattened by
 * ci-release.sh). bytes from stat, sha256 computed from the file; when
 * SHA256SUMS exists every digest is cross-checked against it.
 */
export function collectArtifacts(distDir) {
  const names = readdirSync(distDir).filter((n) => classifyArtifact(n));
  if (names.length === 0) throw new Error(`no installer artifacts in ${distDir}`);
  const sumsPath = join(distDir, 'SHA256SUMS');
  const sums = new Map();
  if (statSync(sumsPath, { throwIfNoEntry: false })) {
    for (const line of readFileSync(sumsPath, 'utf8').split('\n')) {
      const m = /^([0-9a-f]{64})\s+\*?(.+)$/.exec(line.trim());
      if (m) sums.set(m[2].replace(/^\.\//, ''), m[1]);
    }
  }
  const out = [];
  for (const name of names.sort()) {
    const path = join(distDir, name);
    const bytes = statSync(path).size;
    const sha256 = sha256File(path);
    const expected = sums.get(name);
    if (expected !== undefined && expected !== sha256)
      throw new Error(`sha256 mismatch for ${name}: file ${sha256} vs SHA256SUMS ${expected}`);
    out.push({ name, bytes, sha256, path });
  }
  return out;
}

/**
 * name<TAB>url<TAB>ok rows as printed by scripts/mirror-upload.sh.
 * Only rows marked `ok` become mirror links (S3-4).
 */
export function parseMirrorsTsv(text) {
  const map = new Map();
  for (const line of (text ?? '').split('\n')) {
    if (!line.trim()) continue;
    const cols = line.split('\t');
    if (cols.length < 3 || cols[2].trim() !== 'ok') continue;
    map.set(cols[0].trim(), cols[1].trim());
  }
  return map;
}

/** Builds the R-6 asset object for one verified artifact. */
export function buildAsset(artifact, { repo, tag, mirrorUrl }) {
  const cls = classifyArtifact(artifact.name);
  const asset = {
    os: cls.os,
    arch: cls.arch,
    kind: cls.kind,
    name: artifact.name,
    bytes: artifact.bytes,
    sha256: artifact.sha256,
    url: `https://github.com/${repo}/releases/download/${tag}/${encodeURIComponent(artifact.name)}`,
    mirrors: mirrorUrl ? [mirrorUrl] : [],
  };
  if (cls.universal) asset.archNote = 'universal binary: x86_64 + arm64';
  return asset;
}

/**
 * Builds one release entry: verified artifacts + front matter + release
 * metadata. Every size, hash and URL is derived, none is typed.
 */
export function buildReleaseDoc({
  tag,
  title,
  publishedAt,
  prerelease = false,
  notesUrl,
  repo,
  distDir,
  front = {},
  mirrorsTsv = '',
}) {
  const mirrorMap = parseMirrorsTsv(mirrorsTsv);
  const assets = collectArtifacts(distDir).map((a) =>
    buildAsset(a, { repo, tag, mirrorUrl: mirrorMap.get(a.name) }),
  );
  const screenshots = (front.screenshots ?? []).map((s) => ({
    url: `https://github.com/${repo}/releases/download/${tag}/${encodeURIComponent(s.asset)}`,
    alt: s.alt ?? s.asset,
  }));
  const release = {
    version: tag.replace(/^v/, ''),
    tag,
    title: front.title || title,
    publishedAt,
    prerelease: Boolean(front.prerelease ?? prerelease),
    notesUrl,
    highlights: front.highlights ?? [],
    requirements: front.requirements ?? {},
    screenshots,
    assets,
  };
  validateRelease(release);
  return release;
}

function versionKey(tag) {
  const m = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(tag);
  if (!m) return null;
  return [Number(m[1]), Number(m[2]), Number(m[3])];
}

/**
 * Idempotent merge: the release with the same tag is replaced, the others
 * are kept; the list is sorted newest first (publishedAt, then version).
 */
export function mergeReleases(prev, release) {
  const rest = (prev ?? []).filter((r) => r.tag !== release.tag);
  return [...rest, release].sort((a, b) => {
    const byPublished = String(b.publishedAt).localeCompare(String(a.publishedAt));
    if (byPublished !== 0) return byPublished;
    const ka = versionKey(a.tag);
    const kb = versionKey(b.tag);
    if (ka && kb) {
      for (let i = 0; i < 3; i++) if (kb[i] !== ka[i]) return kb[i] - ka[i];
      return 0;
    }
    return b.tag.localeCompare(a.tag);
  });
}

/** The full manifest document (R-6). */
export function buildManifest({ repo, generatedAt, releases }) {
  const doc = {
    schema: 1,
    repository: repo,
    generatedAt,
    latest: releases[0].tag,
    releases,
  };
  validateManifest(doc);
  return doc;
}

/** releases.json — the last 20 releases (R-5), same document shape. */
export function truncateReleases(doc, max = MAX_RELEASES) {
  const releases = doc.releases.slice(0, max);
  return { ...doc, releases };
}

// ---------------------------------------------------------------------------
// validation — the same rules the landing's src/lib/releases.ts enforces
// ---------------------------------------------------------------------------

function isStr(v) { return typeof v === 'string' && v.length > 0; }
function isHttpUrl(v) { return isStr(v) && /^https:\/\//.test(v); }

function validateAsset(a, where) {
  if (typeof a !== 'object' || a === null) throw new Error(`${where} is not an object`);
  if (!OS_NAMES.includes(a.os)) throw new Error(`${where}.os ${JSON.stringify(a.os)}`);
  if (!KINDS.includes(a.kind)) throw new Error(`${where}.kind ${JSON.stringify(a.kind)}`);
  for (const k of ['arch', 'name']) if (!isStr(a[k])) throw new Error(`${where}.${k}`);
  if (typeof a.bytes !== 'number' || !Number.isFinite(a.bytes) || a.bytes < 0)
    throw new Error(`${where}.bytes`);
  if (a.sha256 !== null && !isStr(a.sha256)) throw new Error(`${where}.sha256`);
  if (!isHttpUrl(a.url)) throw new Error(`${where}.url`);
  if (!Array.isArray(a.mirrors) || !a.mirrors.every(isHttpUrl)) throw new Error(`${where}.mirrors`);
}

export function validateRelease(r) {
  if (typeof r !== 'object' || r === null) throw new Error('release is not an object');
  for (const k of ['version', 'tag', 'title', 'publishedAt', 'notesUrl'])
    if (!isStr(r[k])) throw new Error(`release.${k}`);
  if (!isHttpUrl(r.notesUrl)) throw new Error('release.notesUrl');
  if (typeof r.prerelease !== 'boolean') throw new Error('release.prerelease');
  if (!Array.isArray(r.highlights) || !r.highlights.every(isStr))
    throw new Error('release.highlights');
  if (typeof r.requirements !== 'object' || r.requirements === null)
    throw new Error('release.requirements');
  for (const os of OS_NAMES) {
    const v = r.requirements[os];
    if (v !== undefined && !isStr(v)) throw new Error(`release.requirements.${os}`);
  }
  if (!Array.isArray(r.screenshots ?? [])) throw new Error('release.screenshots');
  for (const s of r.screenshots ?? []) {
    if (!isHttpUrl(s.url) || !isStr(s.alt)) throw new Error('release.screenshots entry');
  }
  if (!Array.isArray(r.assets) || r.assets.length === 0) throw new Error('release.assets is empty');
  r.assets.forEach((a, i) => validateAsset(a, `assets[${i}]`));
}

/** Validates a schema-1 manifest; returns it or throws. */
export function validateManifest(doc) {
  if (typeof doc !== 'object' || doc === null) throw new Error('manifest is not an object');
  if (doc.schema !== 1) throw new Error(`unsupported schema ${JSON.stringify(doc.schema)}`);
  if (!isStr(doc.repository) || !/^[^/\s]+\/[^/\s]+$/.test(doc.repository))
    throw new Error('manifest.repository');
  if (!isStr(doc.generatedAt)) throw new Error('manifest.generatedAt');
  if (!isStr(doc.latest)) throw new Error('manifest.latest');
  if (!Array.isArray(doc.releases) || doc.releases.length === 0)
    throw new Error('manifest.releases is empty');
  doc.releases.forEach((r, i) => {
    try { validateRelease(r); } catch (e) { throw new Error(`releases[${i}]: ${e.message}`); }
  });
  if (doc.releases[0].tag !== doc.latest) throw new Error('manifest.latest is not releases[0].tag');
  return doc;
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

function argValue(args, flag) {
  const i = args.indexOf(flag);
  if (i === -1 || i + 1 >= args.length) throw new Error(`missing value for ${flag}`);
  return args[i + 1];
}

function writeJson(path, doc) {
  writeFileSync(path, `${JSON.stringify(doc, null, 2)}\n`);
  return statSync(path).size;
}

function main(argv) {
  const [cmd, ...args] = argv;
  if (cmd === 'front') {
    const [notesPath, outPath, bodyPath] = args;
    const { front, body } = parseFrontMatter(readFileSync(notesPath, 'utf8'));
    writeJson(outPath, front);
    if (bodyPath) writeFileSync(bodyPath, body);
    console.log(`MANIFEST front: ${Object.keys(front).join(', ') || '(none)'} -> ${outPath}`);
    return 0;
  }
  if (cmd === 'build') {
    const dist = argValue(args, '--dist');
    const repo = argValue(args, '--repo');
    const tag = argValue(args, '--tag');
    const outDir = argValue(args, '--out-dir');
    const front = JSON.parse(readFileSync(argValue(args, '--front'), 'utf8'));
    const notesUrl = argValue(args, '--notes-url');
    const publishedAt = argValue(args, '--published-at');
    const prerelease = args.includes('--prerelease-true');
    const title = argValue(args, '--title');
    const prevPath = args.includes('--prev') ? argValue(args, '--prev') : null;
    const mirrorsTsvPath = args.includes('--mirrors-tsv') ? argValue(args, '--mirrors-tsv') : null;
    const generatedAt = args.includes('--generated-at')
      ? argValue(args, '--generated-at')
      : new Date().toISOString();

    let prev = [];
    if (prevPath && statSync(prevPath, { throwIfNoEntry: false })) {
      const prevDoc = JSON.parse(readFileSync(prevPath, 'utf8'));
      prev = Array.isArray(prevDoc) ? prevDoc : (prevDoc.releases ?? []);
    }
    const mirrorsTsv = mirrorsTsvPath && statSync(mirrorsTsvPath, { throwIfNoEntry: false })
      ? readFileSync(mirrorsTsvPath, 'utf8')
      : '';

    const release = buildReleaseDoc({
      tag, title, publishedAt, prerelease, notesUrl, repo, distDir: dist, front, mirrorsTsv,
    });
    const releases = mergeReleases(prev, release);
    const latest = buildManifest({ repo, generatedAt, releases });
    const trimmed = truncateReleases(latest);
    mkdirSync(outDir, { recursive: true });
    const latestBytes = writeJson(join(outDir, 'latest.json'), latest);
    const releasesBytes = writeJson(join(outDir, 'releases.json'), trimmed);
    const fragmentBytes = writeJson(join(outDir, 'release.json'), release);

    const totalMB = release.assets.reduce((s, a) => s + a.bytes, 0) / 1_000_000;
    const mirrored = release.assets.filter((a) => a.mirrors.length > 0).length;
    console.log(
      `MANIFEST build: ${latest.latest} — ${release.assets.length} asset(s), ` +
        `${totalMB.toFixed(1)} MB total, ${mirrored} mirrored, ` +
        `${latest.releases.length} release(s) in latest.json, ${trimmed.releases.length} in releases.json`,
    );
    for (const a of release.assets) console.log(`MANIFEST asset: ${a.name} ${a.bytes}B ${a.sha256.slice(0, 12)}… ${a.mirrors.length ? 'mirror ✓' : ''}`);
    console.log(
      `MANIFEST write: latest.json ${latestBytes}B, releases.json ${releasesBytes}B, ` +
        `releases/${tag}/release.json ${fragmentBytes}B — validated against schema 1`,
    );
    return 0;
  }
  throw new Error(`unknown subcommand: ${cmd || '(none)'}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    process.exit(main(process.argv.slice(2)));
  } catch (e) {
    console.error(`MANIFEST FAIL — ${e.message}`);
    process.exit(1);
  }
}
