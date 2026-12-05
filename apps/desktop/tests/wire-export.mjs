/** Real Rust reports become browser CSV downloads without changing project state. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerWireExport({ page, until, project, replaceProject, baseline }) {
  const query = async (p, request = { type: 'snapshot' }) =>
    p.evaluate(
      async (request) =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(request),
            })
          ).json()
        ).ok,
      request,
    );
  async function downloaded(p, invoke) {
    const next = p.waitForEvent('download');
    await invoke();
    const result = await next;
    assert.equal(result.suggestedFilename(), 'wire-list.csv');
    return readFile(await result.path(), 'utf8');
  }
  test('Wire-list export menu and report panel download actual endpoint CSV without changing history or pane bounds', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      const before = (await query(p)).snapshot;
      const bytes = await readFile(project(), 'utf8');
      await p
        .locator('summary')
        .filter({ hasText: /^Reports$/ })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Export CSV', exact: true })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Wire list', exact: true })
        .click();
      const csv = await downloaded(p, () =>
        p
          .locator('.menu-popup')
          .getByRole('button', { name: 'Export wire list CSV', exact: true })
          .click(),
      );
      assert.match(csv, /^"project_id","conductor_id"/);
      assert.match(csv, /-Controller/);
      assert.equal(csv.split('\n').filter(Boolean).length, 3);
      await p
        .locator('summary')
        .filter({ hasText: /^Reports$/ })
        .click();
      await p.getByRole('button', { name: 'Connection table', exact: true }).click();
      await p.locator('.report-body table').waitFor();
      const bounds = await p.locator('.canvas').boundingBox();
      const second = await downloaded(p, () =>
        p
          .locator('.report-pane')
          .getByRole('button', { name: 'Export wire list CSV', exact: true })
          .click(),
      );
      assert.equal(second, csv);
      await until(
        async () => (await p.locator('.status-message').innerText()) === 'Wire list downloaded',
      );
      assert.deepEqual(await p.locator('.canvas').boundingBox(), bounds);
      const after = (await query(p)).snapshot;
      assert.deepEqual(after.revision, before.revision);
      assert.equal(after.dirty, false);
      assert.equal(await readFile(project(), 'utf8'), bytes);
      assert.equal(
        await p.locator('.quick-access [data-action="document.undo"]').isDisabled(),
        true,
      );
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Wire-list export rejects a real project change between capture and download and permits a fresh retry', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    let downloads = 0;
    p.on('download', () => downloads++);
    try {
      let changed = false;
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request.type === 'report_export' && !changed) {
          changed = true;
          const current = (await query(p)).snapshot;
          const response = await query(p, {
            type: 'edit',
            context: {
              revision: current.revision,
              view: '00000000000000000000000000000001',
              focus: 'canvas',
              selection: [{ kind: 'route', id: '00000000000000000000000000000001' }],
            },
            property: 'stroke_width',
            value: '925',
          });
          assert.ok(response.snapshot.dirty);
        }
        await route.continue();
      });
      await p
        .locator('summary')
        .filter({ hasText: /^Reports$/ })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Export CSV', exact: true })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Wire list', exact: true })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Export wire list CSV', exact: true })
        .click();
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('project changed while choosing'),
      );
      assert.equal(downloads, 0);
      assert.equal((await query(p)).snapshot.dirty, true);
      await p.unroute('**/bridge');
      // Refresh the projection before retrying the captured action.
      await p.reload();
      await p
        .locator('.status-message')
        .filter({ hasText: /^Ready/ })
        .waitFor();
      await p
        .locator('summary')
        .filter({ hasText: /^Reports$/ })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Export CSV', exact: true })
        .click();
      await p
        .locator('.menu-popup')
        .getByRole('button', { name: 'Wire list', exact: true })
        .click();
      const csv = await downloaded(p, () =>
        p
          .locator('.menu-popup')
          .getByRole('button', { name: 'Export wire list CSV', exact: true })
          .click(),
      );
      assert.match(csv, /-Controller/);
      assert.equal(downloads, 1);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
