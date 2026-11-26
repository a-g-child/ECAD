import { menuCommand } from './command-surface.mjs';
/** New project is an explicit lifecycle replacement, not another edit in the previous history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerNewProjectTests({
  page,
  until,
  project,
  replaceProject,
  pressAction,
  root,
}) {
  const dialog = (p) => p.getByRole('dialog', { name: 'New project', exact: true });
  const snapshot = (p) =>
    p.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ type: 'snapshot' }),
            })
          ).json()
        ).ok.snapshot,
    );
  const open = async (p) => {
    await menuCommand(p, 'File', 'document.new');
    await dialog(p).waitFor();
  };
  const create = async (p, name) => {
    await dialog(p).getByRole('button', { name, exact: true }).click();
    await dialog(p).waitFor({ state: 'hidden' });
    await until(async () => (await snapshot(p)).name === 'Untitled project');
    await until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
  };
  test('New project cancels without replacing history and creates a blank editable saved-template sheet', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    await open(p);
    await dialog(p).screenshot({ path: resolve(root, 'target/ui/new-project-review.png') });
    await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await open(p);
    await p.keyboard.press('Escape');
    await dialog(p).waitFor({ state: 'hidden' });
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await open(p);
    await create(p, 'Create project');
    const fresh = await snapshot(p);
    assert.notEqual(fresh.project_handle, before.project_handle);
    assert.equal(fresh.path, null);
    assert.equal(fresh.dirty, true);
    assert.equal(fresh.sheets.length, 1);
    assert.equal(fresh.views.length, 1);
    assert.equal(fresh.scene.length, 0);
    assert.ok(fresh.sheets[0].template.startsWith('saved:'));
    assert.equal(await p.locator('.tree button[data-sheet]').count(), 1);
    assert.equal(await p.locator('.quick-access [data-action="document.undo"]').isDisabled(), true);
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), original);
    await p.setViewportSize({ width: 960, height: 640 });
    await p.screenshot({ path: resolve(root, 'target/ui/new-project.png') });
    await p.locator('.canvas').focus();
    await p.keyboard.press('t');
    const text = p.getByRole('textbox', { name: 'Annotation text', exact: true });
    await text.fill('First new-project note');
    await p.getByRole('textbox', { name: 'Annotation X (µm)', exact: true }).fill('10000');
    await p.getByRole('textbox', { name: 'Annotation Y (µm)', exact: true }).fill('10000');
    const apply = p.getByRole('button', { name: 'Apply', exact: true });
    await until(async () => !(await apply.isDisabled()));
    await apply.click();
    await until(async () => (await snapshot(p)).scene.length === 1);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal((await snapshot(p)).scene.length, 0);
    assert.equal((await snapshot(p)).dirty, true); // the initial unsaved baseline is still unsaved
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('New project reviews dirty changes, saves the old binding and retains untitled state when Save as is unavailable', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    await menuCommand(p, 'File', 'document.metadata.edit');
    const properties = p.getByRole('dialog', { name: 'Project properties', exact: true });
    await properties
      .getByRole('textbox', { name: 'Project title', exact: true })
      .fill('Saved before New');
    await properties.getByRole('button', { name: 'Apply properties', exact: true }).click();
    await properties.waitFor({ state: 'hidden' });
    await until(async () => (await snapshot(p)).dirty);
    const edited = await snapshot(p);
    await open(p);
    await dialog(p).screenshot({ path: resolve(root, 'target/ui/new-project-dirty-review.png') });
    await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.deepEqual((await snapshot(p)).revision, edited.revision);
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), original);
    await open(p);
    await create(p, 'Save and create');
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(saved.metadata['project.title'], 'Saved before New');
    const first = await snapshot(p);
    await open(p);
    await dialog(p).getByRole('button', { name: 'Save and create', exact: true }).click();
    await until(async () =>
      (await dialog(p).getByRole('alert').innerText()).includes('File choosers'),
    );
    assert.deepEqual((await snapshot(p)).revision, first.revision);
    await create(p, 'Discard and create');
    assert.notEqual((await snapshot(p)).project_handle, first.project_handle);
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), saved);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('a delayed New project review rejects a changed revision rather than discarding a later edit', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    await open(p);
    const before = await snapshot(p);
    // An actual bridge edit emulates a native/external delivery while the original review is open.
    await p.evaluate(async () => {
      const { send, inputId } = await import('/src/bridge/transport.ts');
      const s = (await send({ type: 'snapshot' })).snapshot;
      await send({
        type: 'update_metadata',
        context: {
          revision: s.revision,
          selection: [],
          view: null,
          sheet: null,
          focus: 'workspace',
        },
        values: { 'project.title': 'Later edit' },
        input: inputId(),
      });
    });
    await dialog(p).getByRole('button', { name: 'Create project', exact: true }).click();
    await until(async () => (await dialog(p).getByRole('alert').innerText()).includes('changed'));
    const after = await snapshot(p);
    assert.equal(after.project_handle, before.project_handle);
    assert.equal(after.dirty, true);
    assert.notDeepEqual(after.revision, before.revision);
    await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
