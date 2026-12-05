import { assertDialogPresentation } from './dialog-presentation.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';
/** Separate-definition saves and bounded thumbnail browsing use real Rust state and files. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
export function registerSymbolCompletion({
  page,
  until,
  project,
  replaceProject,
  baseline,
  root,
  backendLog,
}) {
  const snapshot = (p) =>
    p.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: '{"type":"snapshot"}',
            })
          ).json()
        ).ok.snapshot,
    );
  test('Save as new symbol reviews its destination and keeps the edited source and exact history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      file = resolve(dirname(project()), 'symbols.json'),
      old = await readFile(file).catch(() => null);
    await rm(file, { force: true });
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await openSymbolEditor(p);
      const name = p.getByRole('textbox', { name: 'Symbol name', exact: true });
      await name.fill('Source still edited');
      await name.press('ControlOrMeta+Enter');
      await until(async () => (await snapshot(p)).symbol_editor.name === 'Source still edited');
      await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
      const source = await snapshot(p),
        session = source.symbol_tab.session;
      const copy = () => p.getByRole('button', { name: 'Save as new symbol', exact: true }).click();
      const dialog = () => p.getByRole('dialog', { name: 'Save as new symbol', exact: true });
      await copy();
      assert.equal(
        await dialog()
          .getByRole('combobox', { name: 'Save new symbol to', exact: true })
          .inputValue(),
        'project',
      );
      await dialog().getByRole('textbox', { name: 'New symbol name', exact: true }).fill(' ');
      await dialog().getByRole('button', { name: 'Save new symbol', exact: true }).click();
      assert.equal(
        await dialog().locator('.settings-error').textContent(),
        'Enter a name for the new symbol',
      );
      await p.setViewportSize({ width: 960, height: 640 });
      await assertDialogPresentation(p, dialog(), 'Save new symbol');
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-save-dialog.png') });
      await p.setViewportSize({ width: 1360, height: 880 });
      await dialog().getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog().waitFor({ state: 'hidden' });
      assert.equal((await snapshot(p)).symbol_tabs.length, 1);
      await copy();
      await dialog()
        .getByRole('textbox', { name: 'New symbol name', exact: true })
        .fill('Independent library copy');
      await dialog()
        .getByRole('combobox', { name: 'Save new symbol to', exact: true })
        .selectOption('library');
      await dialog().getByRole('button', { name: 'Save new symbol', exact: true }).click();
      await dialog().waitFor({ state: 'hidden' });
      await until(
        async () => (await snapshot(p)).symbol_editor.name === 'Independent library copy',
      );
      const copied = await snapshot(p);
      assert.equal(copied.symbol_tabs.length, 2);
      assert.equal(copied.symbol_editor.dirty, false);
      assert.deepEqual(copied.revision, source.revision);
      assert.notEqual(copied.symbol_editor.pins[0].id, source.symbol_editor.pins[0].id);
      const stored = JSON.parse(await readFile(file, 'utf8'));
      assert.equal(stored.definitions.length, 1);
      await p.locator(`[role="tab"][data-editor-key="symbol:${session}"]`).click();
      await until(async () => (await snapshot(p)).symbol_tab.session === session);
      assert.equal((await snapshot(p)).symbol_editor.name, 'Source still edited');
      assert.equal((await snapshot(p)).symbol_editor.dirty, true);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).symbol_editor.name === 'Generic two-pin device');
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).symbol_editor.name === 'Source still edited');
      await copy();
      await dialog()
        .getByRole('textbox', { name: 'New symbol name', exact: true })
        .fill('Independent project copy');
      await dialog().getByRole('button', { name: 'Save new symbol', exact: true }).click();
      await dialog().waitFor({ state: 'hidden' });
      await until(
        async () => (await snapshot(p)).symbol_editor.name === 'Independent project copy',
      );
      assert.equal((await snapshot(p)).symbol_tabs.length, 3);
      assert.equal((await snapshot(p)).symbol_choices.length, 1);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-save-as-new.png') });
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      if (old) await writeFile(file, old);
      else await rm(file, { force: true });
      await replaceProject(original);
    }
  });
  test('Thumbnail and list views share exact revisions and keep bounded SVG work in a reproducible large catalogue', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      file = resolve(dirname(project()), 'symbols.json'),
      old = await readFile(file).catch(() => null);
    const fixture = JSON.parse(
      await readFile(
        resolve(root, 'crates/ecad-adapters/tests/fixtures/symbol-library-v2.json'),
        'utf8',
      ),
    );
    const template = fixture.revisions[0].body,
      metadata = fixture.definitions[0],
      hex = (n) => BigInt(n).toString(16).padStart(32, '0');
    const count = 320;
    fixture.categories = Array.from({ length: 10 }, (_, i) => ({
      id: hex(500 + i),
      parent: i ? hex(499 + i) : null,
      name: `Level ${i + 1}`,
    }));
    fixture.revisions = [];
    fixture.definitions = [];
    for (let i = 0; i < count; i++) {
      const definition = hex(1000 + i);
      for (let rev = 1; rev <= 2; rev++) {
        const body = structuredClone(template);
        body.reference = { definition, revision: hex(100000 + i * 2 + rev) };
        body.artwork.find((a) => a.shape.kind === 'text').shape.content =
          `Geometry ${i} revision ${rev}\n第二行`;
        body.name =
          `Thumbnail ${String(i).padStart(3, '0')} ${rev === 1 ? 'earlier' : 'recommended'}` +
          (i === count - 1 ? ' very long name '.repeat(8) : '');
        fixture.revisions.push({ number: rev, body });
      }
      fixture.definitions.push({
        ...metadata,
        id: definition,
        category: hex(509),
        recommended: hex(100000 + i * 2 + 2),
        description: `Load probe ${i}`,
        tags: ['deterministic', 'seed-1'],
      });
    }
    await writeFile(file, JSON.stringify(fixture));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      const start = performance.now();
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      const d = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await until(async () => (await d.locator('[data-result-key^="library:"]').count()) === count);
      const loaded = performance.now() - start;
      await d.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      await until(async () => (await d.locator('svg[data-thumbnail-revision]').count()) > 2);
      const viewport = d.locator('.symbol-results-viewport');
      for (let step = 1; step <= 16; step++) {
        await viewport.evaluate((e, step) => {
          e.scrollTop = (e.scrollHeight * step) / 16;
        }, step);
        await until(
          async () =>
            await viewport.evaluate((e) => {
              const box = e.getBoundingClientRect();
              const visible = [...e.querySelectorAll('.symbol-thumbnail-art')].filter((n) => {
                const r = n.getBoundingClientRect();
                return r.bottom > box.top && r.top < box.bottom;
              });
              return visible.length > 0 && visible.every((n) => n.querySelector('svg'));
            }),
        );
        assert.ok((await d.locator('svg[data-thumbnail-revision]').count()) < 60);
      }
      await viewport.evaluate((e) => (e.scrollTop = e.scrollHeight));
      await until(
        async () =>
          (await d.locator(`[data-result-key="library:${hex(1000 + count - 1)}"] svg`).count()) ===
          1,
      );
      assert.ok((await d.locator('svg[data-thumbnail-revision]').count()) < 60);
      const bottom = await viewport.evaluate((e) => e.scrollTop);
      await d.getByRole('button', { name: 'List view', exact: true }).click();
      await d.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      assert.ok(Math.abs((await viewport.evaluate((e) => e.scrollTop)) - bottom) < 2);
      await d.locator('.symbol-thumbnail').last().focus();
      await p.keyboard.press('Home');
      await until(
        async () =>
          await p.evaluate(() =>
            document.activeElement?.getAttribute('data-result-key')?.startsWith('builtin:'),
          ),
      );
      const builtinCount = await d
        .locator('.symbol-thumbnail[data-result-key^="builtin:"]')
        .count();
      for (let n = 0; n < builtinCount; n++) await p.keyboard.press('ArrowDown');
      await until(
        async () =>
          (await d
            .locator('.symbol-thumbnail[aria-pressed="true"]')
            .getAttribute('data-result-key')) === `library:${hex(1000)}`,
      );
      const search = d.getByRole('textbox', { name: 'Search symbol library', exact: true });
      const tree = d.getByRole('tree', { name: 'Symbol categories and revisions', exact: true });
      await search.fill(`Thumbnail ${count - 1}`);
      const longName = fixture.revisions.at(-1).body.name;
      const definition = tree.getByRole('treeitem', { name: longName, exact: true });
      await definition.waitFor();
      assert.equal(await definition.getAttribute('title'), longName);
      assert.equal(await definition.locator('svg').getAttribute('data-icon'), 'symbols');
      assert.equal((await definition.boundingBox()).height, 28);
      assert.equal(
        await definition.locator('.tree-label').evaluate((n) => n.scrollWidth > n.clientWidth),
        true,
      );
      await definition.click();
      const revision = d.getByRole('combobox', { name: 'Symbol revision', exact: true });
      assert.equal(await revision.locator('option').count(), 2);
      assert.match(
        await revision.locator('option:checked').innerText(),
        /^Revision 2 · Recommended/,
      );
      assert.equal(await tree.getByRole('treeitem', { name: /^Revision / }).count(), 0);
      const source = tree.locator('[data-tree-key="source:library"]');
      assert.equal(await source.locator('svg').getAttribute('data-icon'), 'folder');
      assert.equal(
        await d.locator('.symbol-library-content').evaluate((n) => n.scrollWidth > n.clientWidth),
        false,
      );
      await search.fill('Thumbnail 000');
      await tree.getByRole('treeitem', { name: 'Thumbnail 000 recommended', exact: true }).click();
      await revision.selectOption(`library:${hex(1000)}:${hex(100001)}`);
      await until(
        async () =>
          (await d.locator(`[data-thumbnail-revision="${hex(1000)}:${hex(100001)}"]`).count()) ===
          1,
      );
      assert.ok(
        (await d.locator('svg[data-thumbnail-revision]').first().textContent()).includes(
          'Geometry 0 revision 1',
        ),
      );
      const revisionChoice = d.getByRole('combobox', { name: 'Symbol revision', exact: true });
      assert.equal(await revisionChoice.locator('option').count(), 2);
      await revisionChoice.selectOption(`library:${hex(1000)}:${hex(100002)}`);
      assert.equal(await d.locator('.symbol-thumbnail').count(), 1);
      await until(
        async () =>
          (await d.locator(`[data-thumbnail-revision="${hex(1000)}:${hex(100002)}"]`).count()) ===
          1,
      );
      await revisionChoice.selectOption(`library:${hex(1000)}:${hex(100001)}`);
      await d.getByRole('button', { name: 'List view', exact: true }).click();
      await d.getByRole('button', { name: 'Thumbnail 000 earlier', exact: true }).waitFor();
      await d.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      const selected = d.locator('.symbol-thumbnail[aria-pressed="true"]');
      assert.equal(await selected.count(), 1);
      await selected.focus();
      await p.keyboard.press('Enter');
      await d.waitFor({ state: 'hidden' });
      await until(async () => (await snapshot(p)).symbol_editor.name === 'Thumbnail 000 earlier');
      assert.equal((await snapshot(p)).symbol_editor.published, `${hex(1000)}:${hex(100001)}`);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await d.getByRole('button', { name: 'Thumbnail view', exact: true }).waitFor();
      assert.equal(
        await d
          .getByRole('button', { name: 'Thumbnail view', exact: true })
          .getAttribute('aria-pressed'),
        'true',
      );
      await d.getByRole('button', { name: 'Close library', exact: true }).click();
      let delayedReload = false;
      await p.route('**/bridge', async (route) => {
        if (route.request().postDataJSON()?.type === 'snapshot' && !delayedReload) {
          delayedReload = true;
          await new Promise((resolve) => setTimeout(resolve, 180));
        }
        await route.continue();
      });
      await p.reload();
      await p
        .waitForFunction(() =>
          document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
        )
        .catch(async (error) => {
          throw new Error(
            `${error.message}; reload status: ${await p.locator('.status-message').textContent()}; page errors: ${JSON.stringify(p.errors)}; backend: ${backendLog()}`,
          );
        });
      assert.equal(delayedReload, true);
      await p.unroute('**/bridge');
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await until(
        async () =>
          (await d
            .getByRole('button', { name: 'Thumbnail view', exact: true })
            .getAttribute('aria-pressed')) === 'true',
      );
      await search.fill('no such symbol');
      await d.getByText('No symbols match this scope and search.', { exact: true }).waitFor();
      await search.fill('Thumbnail 000');
      await until(async () => (await d.locator('svg[data-thumbnail-revision]').count()) > 0);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-library-thumbnails.png') });
      await writeFile(
        resolve(root, 'target/ui/symbol-library-probe.json'),
        JSON.stringify(
          {
            platform: process.platform,
            arch: process.arch,
            seed: 1,
            definitions: count,
            revisions: count * 2,
            load_ms: Math.round(loaded),
            visible_svgs: await d.locator('svg[data-thumbnail-revision]').count(),
          },
          null,
          2,
        ) + '\n',
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      if (old) await writeFile(file, old);
      else await rm(file, { force: true });
      await replaceProject(original);
    }
  });
}
