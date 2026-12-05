/** Palette contrast can be checked offline without a webview or bridge host. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const css = (await readFile(new URL('../src/styles/themes.css', import.meta.url), 'utf8')).replace(
  /\/\*[\s\S]*?\*\//g,
  '',
);
const rules = [...css.matchAll(/([^{}]+)\{([^{}]+)\}/g)];
function paletteTokens(palette, mode) {
  const tokens = {};
  for (const [, selector, body] of rules) {
    const matches = selector.split(',').some((part) => {
      const theme = part.match(/data-theme='([^']+)'/);
      const family = part.match(/data-palette='([^']+)'/);
      return (!theme || theme[1] === mode) && (!family || family[1] === palette);
    });
    if (!matches) continue;
    for (const [, key, value] of body.matchAll(/--([\w-]+):\s*([^;]+);/g))
      tokens[key] = value.trim();
  }
  return tokens;
}
function luminance(hex) {
  assert.match(hex, /^#[\da-f]{6}$/i);
  const [r, g, b] = hex
    .slice(1)
    .match(/../g)
    .map((x) => parseInt(x, 16) / 255)
    .map((x) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
  return r * 0.2126 + g * 0.7152 + b * 0.0722;
}
function contrast(a, b) {
  const x = luminance(a),
    y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
for (const palette of [
  'charcoal',
  'prism',
  'verdant',
  'harbour',
  'kiln',
  'cobalt',
  'tangerine',
  'teal',
  'tomato',
]) {
  for (const mode of ['light', 'dark']) {
    test(`${palette} ${mode} retains readable chrome, control labels and editor identity cues`, () => {
      const t = paletteTokens(palette, mode);
      const check = (ink, fill, minimum = 4.5) =>
        assert.ok(
          contrast(t[ink], t[fill]) >= minimum,
          `${ink}/${fill}: ${contrast(t[ink], t[fill]).toFixed(2)}`,
        );
      for (const fill of ['panel', 'raised', 'field', 'ribbon', 'canvas-surround']) {
        check('text', fill);
        check('muted', fill);
      }
      check('symbol-contact', 'symbol-contact-fill', 3);
      for (const role of ['symbol-contact', 'symbol-warning', 'symbol-selected']) {
        check(role, 'canvas-surround', 3);
      }
      if (['cobalt', 'tangerine', 'teal', 'tomato'].includes(palette)) {
        for (const role of [
          'panel',
          'surface',
          'raised',
          'field',
          'chrome',
          'ribbon',
          'canvas-surround',
          'line',
          'hover',
        ]) {
          const channels = t[role]
            .slice(1)
            .match(/../g)
            .map((x) => parseInt(x, 16));
          assert.equal(Math.max(...channels) - Math.min(...channels), 0, `${role} stays neutral`);
        }
        const accent = t.accent
          .slice(1)
          .match(/../g)
          .map((x) => parseInt(x, 16));
        assert.ok(
          (Math.max(...accent) - Math.min(...accent)) / Math.max(...accent) >= 0.6,
          'accent remains saturated',
        );
      }
      check('selection-text', 'selection');
      const subdued = ['charcoal', 'prism'].includes(palette);
      if (mode === 'dark' && !subdued)
        assert.ok(luminance(t['selection-text']) < 0.05, 'vivid dark-mode selections use dark ink');
      const selection = t.selection
        .slice(1)
        .match(/../g)
        .map((x) => parseInt(x, 16));
      const saturation = (Math.max(...selection) - Math.min(...selection)) / Math.max(...selection);
      if (subdued) assert.ok(saturation < 0.5, 'selection stays subdued');
      else assert.ok(saturation >= 0.6, 'selection fill remains saturated');
      for (const role of ['connectivity', 'annotation', 'error']) check(role, 'ribbon', 3);
      check('accent-ink', 'accent-solid');
      for (const kind of ['sheet', 'template', 'symbol']) {
        check(`${kind}-accent`, `${kind}-soft`, 3);
        check(`${kind}-accent`, 'panel', 3);
        check(`${kind}-accent`, 'ribbon', 3);
        check('text', `${kind}-soft`);
      }
    });
  }
}
