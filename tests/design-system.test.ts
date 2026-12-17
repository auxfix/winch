import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = resolve(process.cwd(), "src");
const APP_CSS = readFileSync(resolve(ROOT, "App.css"), "utf8");
const BRAND_CSS = readFileSync(resolve(ROOT, "../brand/brand.css"), "utf8");

function declarations(block: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const m of block.matchAll(/--([\w-]+)\s*:\s*([^;]+);/g)) {
    out[`--${m[1]}`] = m[2].trim();
  }
  return out;
}
const brandVars = declarations(BRAND_CSS.match(/:root\s*\{([\s\S]*?)\}/)![1]);
const rootBlock = APP_CSS.match(/:root\s*\{([\s\S]*?)\}/)![1];
const lightBlock = APP_CSS.match(/:root\[data-theme="light"\]\s*\{([\s\S]*?)\}/)![1];
const dark = { ...brandVars, ...declarations(rootBlock) };
const light = { ...dark, ...declarations(lightBlock) };

function resolveVar(vars: Record<string, string>, value: string): string {
  let out = value.trim();
  for (let i = 0; i < 8; i++) {
    const m = out.match(/^var\((--[\w-]+)\)$/);
    if (!m) break;
    out = vars[m[1]] ?? out;
  }
  return out;
}

type Rgba = [number, number, number, number];
function parseColor(input: string): Rgba {
  const s = input.trim();
  if (s.startsWith("#")) {
    const h = s.slice(1);
    const full = h.length === 3 ? h.split("").map((c) => c + c).join("") : h;
    return [parseInt(full.slice(0, 2), 16), parseInt(full.slice(2, 4), 16), parseInt(full.slice(4, 6), 16), 1];
  }
  const m = s.match(/rgba?\(([^)]+)\)/);
  if (m) {
    const parts = m[1].split(",").map((x) => Number(x.trim()));
    return [parts[0], parts[1], parts[2], parts[3] ?? 1];
  }
  throw new Error(`unparseable color: ${input}`);
}
function over(fg: Rgba, bg: Rgba): Rgba {
  const a = fg[3];
  return [
    fg[0] * a + bg[0] * (1 - a),
    fg[1] * a + bg[1] * (1 - a),
    fg[2] * a + bg[2] * (1 - a),
    1,
  ];
}
function luminance([r, g, b]: Rgba): number {
  const f = (v: number) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
}
function contrast(a: Rgba, b: Rgba): number {
  const l1 = luminance(a);
  const l2 = luminance(b);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

describe("U-3 design system tokens", () => {
  it("declares color, spacing, radius, type, elevation and motion tokens", () => {
    for (const name of ["--bg", "--surface-solid", "--text", "--text-dim", "--accent", "--ok", "--warn", "--err"]) {
      expect(dark[name], name).toBeDefined();
      expect(light[name], name).toBeDefined();
    }
    for (const prefix of ["--space-", "--radius-", "--elevation-", "--motion-"]) {
      expect(Object.keys(dark).some((k) => k.startsWith(prefix)), prefix).toBe(true);
    }
    for (const name of ["--text-2xs", "--text-xs", "--text-sm", "--text-md", "--text-base", "--text-lg", "--text-xl"]) {
      expect(brandVars[name], name).toBeDefined();
    }
    // components use the tokens rather than one-off values
    expect(APP_CSS).toMatch(/var\(--space-/);
    expect(APP_CSS).toMatch(/var\(--radius-/);
    expect(APP_CSS).toMatch(/var\(--elevation-/);
    expect(APP_CSS).toMatch(/var\(--motion-/);
  });
});

describe("U-4 contrast gate", () => {
  for (const [name, vars] of [["dark", dark], ["light", light]] as const) {
    it(`${name} theme text tokens are >= 4.5:1 on every background`, () => {
      const bg = parseColor(resolveVar(vars, vars["--bg"]));
      const surface = over(parseColor(resolveVar(vars, vars["--surface"])), bg);
      const solids = ["--bg", "--surface-solid", "--surface-2"].map((k) =>
        parseColor(resolveVar(vars, vars[k])),
      );
      const backgrounds = [...solids, surface];
      for (const fgName of ["--text", "--text-dim", "--text-faint"]) {
        const fg = parseColor(resolveVar(vars, vars[fgName]));
        for (const bgc of backgrounds) {
          const ratio = contrast(fg, bgc);
          expect(ratio, `${name} ${fgName} contrast`).toBeGreaterThanOrEqual(4.5);
        }
      }
      const accent = parseColor(resolveVar(vars, vars["--accent"]));
      const accent2 = parseColor(resolveVar(vars, vars["--accent-2"]));
      const onAccent = parseColor(resolveVar(vars, vars["--accent-contrast"]));
      expect(contrast(onAccent, accent)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(onAccent, accent2)).toBeGreaterThanOrEqual(4.5);
    });
  }
});

describe("U-5 motion rules", () => {
  const motionMs = (raw: string): number => {
    const m = raw.match(/var\((--motion-[\w-]+)\)/);
    if (m) return motionMs(dark[m[1]] ?? "");
    const t = raw.match(/([\d.]+)(ms|s)/);
    if (!t) return 0;
    return t[2] === "s" ? Number(t[1]) * 1000 : Number(t[1]);
  };
  const noComments = APP_CSS.replace(/\/\*[\s\S]*?\*\//g, "");

  it("keeps transitions to one-shot 150–200 ms", () => {
    const transitions = [...noComments.matchAll(/\btransition:\s*([^;]+);/g)];
    expect(transitions.length).toBeGreaterThan(0);
    for (const t of transitions) {
      const times = [...t[1].matchAll(/(?:var\(--motion-[\w-]+\)|[\d.]+m?s)/g)];
      for (const tm of times) {
        const ms = motionMs(tm[0]);
        expect(ms, `transition ${t[1]}`).toBeGreaterThanOrEqual(150);
        expect(ms, `transition ${t[1]}`).toBeLessThanOrEqual(200);
      }
    }
  });

  it("has no perpetual animation except spinner and indeterminate bar", () => {
    const animations = [...noComments.matchAll(/\banimation:\s*([^;]+);/g)];
    for (const a of animations) {
      const value = a[1].trim();
      const infinite = /\binfinite\b/.test(value);
      if (infinite) {
        expect(value, `infinite animation ${value}`).toMatch(/^(spin|slide)\b/);
      } else {
        const ms = motionMs(value);
        expect(ms, `animation ${value}`).toBeGreaterThanOrEqual(150);
        expect(ms, `animation ${value}`).toBeLessThanOrEqual(200);
      }
    }
  });

  it("has no animated blur or backdrop-filter and respects reduced motion", () => {
    expect(noComments).not.toMatch(/filter\s*:\s*blur\(/);
    expect(noComments).not.toMatch(/backdrop-filter\s*:/);
    const reduced = noComments.match(/@media\s*\(prefers-reduced-motion:\s*reduce\)\s*\{([\s\S]*?)\n\}/);
    expect(reduced).not.toBeNull();
    expect(reduced![1]).toMatch(/animation-duration:\s*0\.001ms\s*!important/);
    expect(reduced![1]).toMatch(/transition-duration:\s*0\.001ms\s*!important/);
  });
});
