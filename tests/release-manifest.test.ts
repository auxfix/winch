// Tests for scripts/release-manifest.mjs (PR 11, R-5/R-6): front-matter
// parsing, bytes/sha256 read from real fixture files, idempotent merge,
// schema validation, the 20-release truncation, mirrors only for checked
// URLs. Fixtures are created in a temp dir — no engine, no network.
import { describe, expect, it } from 'vitest';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  parseFrontMatter,
  classifyArtifact,
  collectArtifacts,
  parseMirrorsTsv,
  buildAsset,
  buildReleaseDoc,
  mergeReleases,
  buildManifest,
  truncateReleases,
  validateManifest,
} from '../scripts/release-manifest.mjs';

function digest(content) {
  return createHash('sha256').update(content).digest('hex');
}

function makeDist() {
  const dist = mkdtempSync(join(tmpdir(), 'winch-manifest-'));
  // "installers": tiny but real files with known content
  writeFileSync(join(dist, 'Winch_0.1.0_amd64.deb'), 'deb-bytes'.repeat(7));
  writeFileSync(join(dist, 'Winch_0.1.0_x64.AppImage'), 'appimage-bytes'.repeat(5));
  writeFileSync(join(dist, 'Winch_0.1.0_x64-setup.exe'), 'exe-bytes'.repeat(11));
  writeFileSync(join(dist, 'Winch_0.1.0.dmg'), 'universal-dmg-bytes'.repeat(3));
  return dist;
}

const goodFront = {
  title: 'Winch v0.1.0',
  highlights: ['Persistent download queue', 'Six output presets'],
  requirements: { windows: 'Windows 10+', macos: 'macOS 12+', linux: 'glibc 2.31+' },
  screenshots: [{ asset: 'winch-downloads.png', alt: 'The Downloads tab' }],
};

function releaseFor(dist, overrides = {}) {
  return buildReleaseDoc({
    tag: 'v0.1.0',
    title: 'Winch v0.1.0',
    publishedAt: '2026-12-13T10:00:00Z',
    notesUrl: 'https://github.com/auxfix/winch/releases/tag/v0.1.0',
    repo: 'auxfix/winch',
    distDir: dist,
    front: goodFront,
    ...overrides,
  });
}

describe('parseFrontMatter', () => {
  it('parses the full block and strips it from the body', () => {
    const text = [
      '---',
      'title: Winch v0.1.0',
      'highlights:',
      '  - Persistent download queue',
      '  - "Six output presets"',
      'requirements:',
      '  windows: Windows 10+',
      '  macos: macOS 12+',
      '  linux: glibc 2.31+',
      'screenshots:',
      '  - asset: winch-downloads.png',
      '    alt: The Downloads tab',
      '---',
      '',
      '# Winch v0.1.0',
      '',
      '<!-- pipelines -->',
    ].join('\n');
    const { front, body, hasFront } = parseFrontMatter(text);
    expect(hasFront).toBe(true);
    expect(front.title).toBe('Winch v0.1.0');
    expect(front.highlights).toEqual(['Persistent download queue', 'Six output presets']);
    expect(front.requirements).toEqual({
      windows: 'Windows 10+',
      macos: 'macOS 12+',
      linux: 'glibc 2.31+',
    });
    expect(front.screenshots).toEqual([
      { asset: 'winch-downloads.png', alt: 'The Downloads tab' },
    ]);
    expect(body).toBe('# Winch v0.1.0\n\n<!-- pipelines -->');
  });

  it('keeps a highlight that merely contains a colon as one scalar', () => {
    // found while writing the real v0.1.0 notes: "A persistent download
    // queue: add many links…" was taken for a `- key: value` pair and
    // crashed the list parser — the Release rehearsal would have failed
    const text = [
      '---',
      'title: Winch v0.1.0',
      'highlights:',
      '  - A persistent download queue: pause, resume, retry',
      '  - Six output presets',
      'screenshots:',
      '  - asset: a.png',
      '    alt: The A tab',
      '---',
      '# Winch v0.1.0',
    ].join('\n');
    const { front } = parseFrontMatter(text);
    expect(front.highlights).toEqual([
      'A persistent download queue: pause, resume, retry',
      'Six output presets',
    ]);
    expect(front.screenshots).toEqual([{ asset: 'a.png', alt: 'The A tab' }]);
  });

  it('passes notes without front matter through untouched', () => {
    const { front, body, hasFront } = parseFrontMatter('# just notes\n');
    expect(hasFront).toBe(false);
    expect(front).toEqual({});
    expect(body).toBe('# just notes\n');
  });

  it('tolerates values containing colons', () => {
    const { front } = parseFrontMatter('---\ntitle: Winch: the good parts\n---\nbody\n');
    expect(front.title).toBe('Winch: the good parts');
  });
});

describe('classifyArtifact', () => {
  it('maps every installer kind', () => {
    expect(classifyArtifact('Winch_0.1.0_amd64.deb')).toMatchObject({ os: 'linux', kind: 'deb' });
    expect(classifyArtifact('Winch_0.1.0_x64.AppImage')).toMatchObject({
      os: 'linux', kind: 'appimage', arch: 'x86_64',
    });
    expect(classifyArtifact('Winch_0.1.0_x64-setup.exe')).toMatchObject({
      os: 'windows', kind: 'nsis', arch: 'x86_64',
    });
    expect(classifyArtifact('Winch_0.1.0_arm64.dmg')).toMatchObject({ os: 'macos', kind: 'dmg' });
  });

  it('marks the universal DMG as universal, arch x86_64', () => {
    const cls = classifyArtifact('Winch_0.1.0.dmg');
    expect(cls).toMatchObject({ os: 'macos', kind: 'dmg', arch: 'x86_64', universal: true });
  });

  it('returns null for non-artifacts', () => {
    expect(classifyArtifact('SHA256SUMS')).toBeNull();
    expect(classifyArtifact('notes.txt')).toBeNull();
  });
});

describe('collectArtifacts', () => {
  it('reads bytes and sha256 from the real fixture files', () => {
    const dist = makeDist();
    try {
      const artifacts = collectArtifacts(dist);
      expect(artifacts).toHaveLength(4);
      const deb = artifacts.find((a) => a.name.endsWith('.deb'));
      expect(deb.bytes).toBe('deb-bytes'.repeat(7).length);
      expect(deb.sha256).toBe(digest('deb-bytes'.repeat(7)));
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });

  it('cross-checks against SHA256SUMS and rejects a mismatch', () => {
    const dist = makeDist();
    try {
      writeFileSync(
        join(dist, 'SHA256SUMS'),
        `${'0'.repeat(64)}  Winch_0.1.0_amd64.deb\n`,
      );
      expect(() => collectArtifacts(dist)).toThrow(/sha256 mismatch/);
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });
});

describe('mirrors', () => {
  it('keeps only rows marked ok (S3-4)', () => {
    const tsv = [
      'Winch_0.1.0_amd64.deb\thttps://cdn.example.com/releases/v0.1.0/deb\tok',
      'Winch_0.1.0_x64.AppImage\thttps://cdn.example.com/releases/v0.1.0/ai\tfail',
    ].join('\n');
    const map = parseMirrorsTsv(tsv);
    expect(map.size).toBe(1);
    expect(map.has('Winch_0.1.0_amd64.deb')).toBe(true);
    const dist = makeDist();
    try {
      const assets = collectArtifacts(dist).map((a) =>
        buildAsset(a, {
          repo: 'auxfix/winch',
          tag: 'v0.1.0',
          mirrorUrl: map.get(a.name),
        }),
      );
      const deb = assets.find((a) => a.name.endsWith('.deb'));
      const appimage = assets.find((a) => a.name.endsWith('.AppImage'));
      expect(deb.mirrors).toEqual(['https://cdn.example.com/releases/v0.1.0/deb']);
      expect(appimage.mirrors).toEqual([]);
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });
});

describe('buildReleaseDoc', () => {
  it('derives every URL, size and hash; nothing typed', () => {
    const dist = makeDist();
    try {
      const rel = releaseFor(dist);
      expect(rel.version).toBe('0.1.0');
      expect(rel.title).toBe('Winch v0.1.0');
      expect(rel.highlights).toEqual(goodFront.highlights);
      expect(rel.requirements.linux).toBe('glibc 2.31+');
      expect(rel.screenshots).toEqual([
        {
          url: 'https://github.com/auxfix/winch/releases/download/v0.1.0/winch-downloads.png',
          alt: 'The Downloads tab',
        },
      ]);
      const dmg = rel.assets.find((a) => a.kind === 'dmg');
      expect(dmg.arch).toBe('x86_64');
      expect(dmg.archNote).toMatch(/universal/);
      const deb = rel.assets.find((a) => a.kind === 'deb');
      expect(deb.url).toBe(
        'https://github.com/auxfix/winch/releases/download/v0.1.0/Winch_0.1.0_amd64.deb',
      );
      expect(deb.sha256).toBe(digest('deb-bytes'.repeat(7)));
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });
});

describe('mergeReleases + buildManifest', () => {
  const old = {
    version: '0.0.1',
    tag: 'v0.0.1',
    title: 'Winch v0.0.1',
    publishedAt: '2026-12-09T16:54:20Z',
    prerelease: false,
    notesUrl: 'https://github.com/auxfix/winch/releases/tag/v0.0.1',
    highlights: ['first'],
    requirements: {},
    assets: [
      {
        os: 'linux', arch: 'x86_64', kind: 'deb', name: 'old.deb', bytes: 1,
        sha256: null, url: 'https://github.com/auxfix/winch/releases/download/v0.0.1/old.deb',
        mirrors: [],
      },
    ],
  };

  it('inserts into an empty list and sorts newest first', () => {
    const dist = makeDist();
    try {
      const merged = mergeReleases([], releaseFor(dist));
      expect(merged.map((r) => r.tag)).toEqual(['v0.1.0']);
      const doc = buildManifest({
        repo: 'auxfix/winch',
        generatedAt: '2026-12-13T10:00:00Z',
        releases: merged,
      });
      expect(doc.latest).toBe('v0.1.0');
      expect(() => validateManifest(doc)).not.toThrow();
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });

  it('keeps the previous release first when it is newer', () => {
    const dist = makeDist();
    try {
      // pretend v0.1.0 was published after v0.0.1 — order must flip
      const rel = releaseFor(dist, { publishedAt: '2026-12-01T00:00:00Z' });
      const merged = mergeReleases([old], rel);
      expect(merged.map((r) => r.tag)).toEqual(['v0.0.1', 'v0.1.0']);
      const doc = buildManifest({
        repo: 'auxfix/winch',
        generatedAt: '2026-12-13T10:00:00Z',
        releases: merged,
      });
      expect(doc.latest).toBe('v0.0.1');
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });

  it('replaces only its own tag on a re-run (idempotent)', () => {
    const dist = makeDist();
    try {
      const first = releaseFor(dist);
      const once = mergeReleases([old], first);
      // a second run with different asset sizes must replace v0.1.0 only
      const second = releaseFor(dist, { publishedAt: '2026-12-13T11:00:00Z' });
      const twice = mergeReleases(once, second);
      expect(twice).toHaveLength(2);
      expect(twice.find((r) => r.tag === 'v0.1.0').publishedAt).toBe('2026-12-13T11:00:00Z');
      expect(twice.find((r) => r.tag === 'v0.0.1')).toBe(old);
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });

  it('truncates releases.json to the last 20', () => {
    const many = Array.from({ length: 25 }, (_, i) => ({
      ...old,
      tag: `v0.0.${i + 1}`,
      version: `0.0.${i + 1}`,
      publishedAt: `2026-01-${String((i % 28) + 1).padStart(2, '0')}T00:00:00Z`,
    }));
    const doc = buildManifest({
      repo: 'auxfix/winch',
      generatedAt: '2026-12-13T10:00:00Z',
      releases: many,
    });
    expect(doc.releases).toHaveLength(25);
    const trimmed = truncateReleases(doc);
    expect(trimmed.releases).toHaveLength(20);
    expect(() => validateManifest(trimmed)).not.toThrow();
  });
});

describe('validateManifest', () => {
  it('rejects a bad schema, a bad kind, an empty list and a non-https mirror', () => {
    const dist = makeDist();
    try {
      const rel = releaseFor(dist);
      const doc = buildManifest({
        repo: 'auxfix/winch', generatedAt: '2026-12-13T10:00:00Z', releases: [rel],
      });
      expect(() => validateManifest({ ...doc, schema: 2 })).toThrow(/schema/);
      const badKind = JSON.parse(JSON.stringify(doc));
      badKind.releases[0].assets[0].kind = 'zip';
      expect(() => validateManifest(badKind)).toThrow(/kind/);
      expect(() => validateManifest({ ...doc, releases: [] })).toThrow(/empty/);
      const badMirror = JSON.parse(JSON.stringify(doc));
      badMirror.releases[0].assets[0].mirrors = ['ftp://example.com/x'];
      expect(() => validateManifest(badMirror)).toThrow(/mirrors/);
      const badLatest = JSON.parse(JSON.stringify(doc));
      badLatest.latest = 'v9.9.9';
      expect(() => validateManifest(badLatest)).toThrow(/latest/);
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });

  it('accepts what the landing schema accepts (extra keys tolerated)', () => {
    const dist = makeDist();
    try {
      const rel = releaseFor(dist);
      const doc = buildManifest({
        repo: 'auxfix/winch', generatedAt: '2026-12-13T10:00:00Z', releases: [rel],
      });
      const withExtras = JSON.parse(JSON.stringify(doc));
      withExtras.releases[0].source = 'manifest'; // the landing adds its own key
      expect(() => validateManifest(withExtras)).not.toThrow();
    } finally {
      rmSync(dist, { recursive: true, force: true });
    }
  });
});
