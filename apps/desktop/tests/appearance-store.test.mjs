/** Storage/media lifecycle tests without a network host; browser workflows remain separate. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';

const source = await readFile(
  new URL('../src/workspace/appearance-preferences.ts', import.meta.url),
  'utf8',
);
const compiled = ts.transpileModule(source, {
  compilerOptions: { module: ts.ModuleKind.CommonJS },
}).outputText;
function platform(raw = null) {
  const dataset = {},
    events = {},
    media = {
      matches: false,
      addEventListener: (_, callback) => {
        events.media = callback;
      },
    };
  let saved = raw,
    editing = false,
    writeFails = false;
  const context = {
    exports: {},
    matchMedia: () => media,
    document: { documentElement: { dataset }, querySelector: () => editing },
    window: {
      addEventListener: (name, callback) => {
        events[name] = callback;
      },
    },
    localStorage: {
      getItem: () => saved,
      setItem: (_, value) => {
        if (writeFails) throw new Error('Full');
        saved = value;
      },
    },
  };
  vm.runInNewContext(compiled, context);
  return {
    store: context.exports.appearancePreferences,
    dataset,
    get raw() {
      return saved;
    },
    failWrites() {
      writeFails = true;
    },
    edit() {
      editing = true;
    },
    external(value) {
      saved = JSON.stringify(value);
      events.storage({ key: 'ecad.appearance.v1' });
    },
    dark() {
      media.matches = true;
      events.media();
    },
  };
}
const choice = (palette, theme = 'dark') => ({
  palette,
  theme,
  density: 'comfortable',
  sheet: 'white',
});

test('appearance store preserves legacy bytes until a changed explicit apply and restores palette baselines', () => {
  const legacy = JSON.stringify({ version: 1, theme: 'light', density: 'compact' });
  const p = platform(legacy);
  assert.equal(p.dataset.palette, 'verdant');
  p.store.preview(choice('harbour'));
  assert.equal(p.dataset.palette, 'harbour');
  p.store.cancel();
  assert.equal(p.raw, legacy);
  assert.equal(p.dataset.palette, 'verdant');
  p.store.apply(choice('kiln'));
  assert.deepEqual(JSON.parse(p.raw), { version: 3, ...choice('kiln') });
  p.store.preview(choice('harbour'));
  p.store.cancel();
  assert.equal(p.dataset.palette, 'kiln');
  assert.equal(p.store.issue, '');
});

test('appearance store retains unknown palette/fields and future schemas until explicit reset', () => {
  for (const invalid of [
    { version: 3, ...choice('unknown') },
    { version: 3, ...choice('kiln'), extra: true },
    { version: 4, ...choice('harbour') },
    { version: 3, ...choice('harbour'), sheet: 'unknown' },
    { version: 1, theme: 'dark', density: 'compact', palette: 'kiln' },
  ]) {
    const raw = JSON.stringify(invalid),
      p = platform(raw);
    assert.equal(p.dataset.palette, 'charcoal');
    assert.match(p.store.issue, /retained/);
    p.store.apply(choice('harbour'));
    assert.equal(p.raw, raw);
    assert.equal(p.dataset.palette, 'harbour');
    p.store.apply(choice('kiln'), true);
    assert.deepEqual(JSON.parse(p.raw), { version: 3, ...choice('kiln') });
  }
});

test('appearance store keeps local preview through external commits and follows system without changing palette', () => {
  const p = platform();
  p.edit();
  p.store.preview(choice('harbour', 'light'));
  p.external({ version: 3, ...choice('kiln', 'system'), sheet: 'dark' });
  assert.equal(p.dataset.palette, 'harbour');
  assert.equal(p.dataset.theme, 'light');
  p.store.cancel();
  assert.equal(p.dataset.palette, 'kiln');
  p.dark();
  assert.equal(p.dataset.palette, 'kiln');
  assert.equal(p.dataset.theme, 'dark');
  assert.equal(p.dataset.sheetStyle, 'dark');
});

test('appearance store retains the applied session palette after failed writes', () => {
  const p = platform();
  p.failWrites();
  p.store.apply(choice('harbour'));
  assert.equal(p.raw, null);
  assert.match(p.store.issue, /session only/);
  p.store.preview(choice('kiln'));
  p.store.cancel();
  assert.equal(p.dataset.palette, 'harbour');
});

test('new workspaces follow the system in Charcoal without writing a preference', () => {
  const p = platform();
  assert.equal(p.dataset.palette, 'charcoal');
  p.dark();
  assert.equal(p.dataset.theme, 'dark');
  assert.equal(p.dataset.palette, 'charcoal');
  assert.equal(p.raw, null);
});

test('neutral accent palettes save and reopen as supported appearance choices', () => {
  for (const palette of ['charcoal', 'prism', 'cobalt', 'tangerine', 'teal', 'tomato']) {
    const p = platform();
    p.store.apply(choice(palette));
    const reopened = platform(p.raw);
    assert.equal(reopened.dataset.palette, palette);
    assert.equal(reopened.dataset.theme, 'dark');
    assert.equal(reopened.store.issue, '');
  }
});
