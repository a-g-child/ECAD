import { placeTestLabel } from './global-label-placement.mjs';
import { activeSheetId } from './sheet-navigation.mjs';
import { clickCommand, commandControl } from './command-surface.mjs';
/** Page/electrical navigation uses real loaded documents, shared actions and sheet guards. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerExplorerTests({
  page,
  button,
  until,
  bounds,
  root,
  project,
  pressAction,
  replaceProject,
}) {
  const pages = (p) => p.locator('.tree[data-mode="pages"]');
  const electrical = (p) => p.locator('.tree[data-mode="electrical"]');
  const sheet = (p, id) => pages(p).locator(`button[data-sheet="${id}"]`);
  const dialog = (p) => p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
  const control = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const field = (p, name) => dialog(p).getByRole('textbox', { name, exact: true });
  async function mode(p, name) {
    await button(p, name === 'pages' ? 'Project pages' : 'Electrical explorer').click();
    await p.waitForFunction((name) => document.querySelector('.tree')?.dataset.mode === name, name);
    await until(async () => !(await button(p, 'Save project').isDisabled()));
  }
  async function cover(p) {
    await clickCommand(p, 'Sheets and paper');
    await dialog(p).waitFor();
    await control(p, 'New sheet').click();
    await until(async () => !(await field(p, 'Sheet title').isDisabled()));
    await field(p, 'Drawing number').fill('COVER');
    await field(p, 'Sheet title').fill('Cover sheet');
    await dialog(p).getByRole('combobox', { name: 'Placed drawing view' }).selectOption('');
    await until(async () => !(await control(p, 'Apply sheet').isDisabled()));
    await control(p, 'Apply sheet').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await until(async () => !(await button(p, 'Save project').isDisabled()));
    return pages(p)
      .getByRole('button', { name: /COVER · Cover sheet/ })
      .getAttribute('data-sheet');
  }
  test('explorer sheet drag ordering preserves numbers and active view with exact history and document boundaries', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const data = structuredClone(original);
    const source = data.sheets[0];
    const ids = Array.from({ length: 5 }, (_, i) => (100 + i).toString(16).padStart(32, '0'));
    data.sheets = ids.map((id, i) => ({
      ...source,
      id,
      number: `DRAG-${i}`,
      title: `Drag sheet ${i}`,
      placement: null,
    }));
    data.drawing_documents = [
      { ...data.drawing_documents[0], title: 'Drag main', sheets: ids.slice(0, 3) },
      {
        ...data.drawing_documents[0],
        id: 'f'.repeat(32),
        number: 'DND2',
        title: 'Drag secondary',
        sheets: ids.slice(3),
      },
    ];
    await replaceProject(data);
    const p = await page({ electrical: false });
    await pressAction(p, 'Save project', 'Project saved');
    const baseline = JSON.parse(await readFile(project(), 'utf8'));
    const active = await activeSheetId(p);
    const order = () =>
      pages(p)
        .locator('button[data-sheet]')
        .evaluateAll((rows) => rows.map((row) => row.dataset.sheet));
    const drag = async (from, to, after = true) => {
      await sheet(p, from).dragTo(sheet(p, to), { targetPosition: { x: 40, y: after ? 24 : 2 } });
    };
    await drag(ids[0], ids[2]);
    await until(
      async () =>
        JSON.stringify(await order()) === JSON.stringify([ids[1], ids[2], ids[0], ids[3], ids[4]]),
    );
    assert.equal(await activeSheetId(p), active);
    assert.equal(await sheet(p, active).getAttribute('aria-current'), 'page');
    await pressAction(p, 'Save project', 'Project saved');
    const moved = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(moved.drawing_documents[0].sheets, [ids[1], ids[2], ids[0]]);
    assert.deepEqual(moved.drawing, baseline.drawing);
    assert.deepEqual(
      [...moved.sheets].sort((a, b) => a.id.localeCompare(b.id)),
      [...baseline.sheets].sort((a, b) => a.id.localeCompare(b.id)),
    );
    await pressAction(p, 'Undo', 'Undo complete');
    await drag(ids[0], ids[0]);
    assert.equal(await commandControl(p, 'Redo').isDisabled(), false);
    await pressAction(p, 'Redo', 'Redo complete');
    await drag(ids[0], ids[3]);
    assert.deepEqual(await order(), [ids[1], ids[2], ids[0], ids[3], ids[4]]);
    assert.equal(await pages(p).locator('[data-sheet-drop]').count(), 0);
    // Reordering the second document must use its global offset without transferring ownership.
    await drag(ids[4], ids[3], false);
    await until(
      async () =>
        JSON.stringify(await order()) === JSON.stringify([ids[1], ids[2], ids[0], ids[4], ids[3]]),
    );
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Save project', 'Project saved');
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), baseline);
    // A cancelled gesture clears the insertion marker and keeps redo.
    const transfer = await p.evaluateHandle(() => new DataTransfer());
    await sheet(p, ids[0]).dispatchEvent('dragstart', { dataTransfer: transfer });
    const box = await sheet(p, ids[2]).boundingBox();
    await sheet(p, ids[2]).dispatchEvent('dragover', {
      dataTransfer: transfer,
      clientY: box.y + 24,
    });
    assert.equal(await pages(p).locator('[data-sheet-drop]').count(), 1);
    await sheet(p, ids[0]).press('Escape');
    await sheet(p, ids[2]).dispatchEvent('drop', { dataTransfer: transfer, clientY: box.y + 24 });
    assert.equal(await pages(p).locator('[data-sheet-drop]').count(), 0);
    assert.equal(await commandControl(p, 'Redo').isDisabled(), false);
    assert.deepEqual(await order(), ids);
    await p.reload();
    await pages(p).waitFor();
    assert.deepEqual(await order(), ids);
    assert.deepEqual(p.errors, []);
    await transfer.dispose();
    await p.close();
    await replaceProject(original);
  });
  test('Pages is the default; mode actions preserve selection, history, expansion and fixed panes', async () => {
    const p = await page({ electrical: false }),
      before = await bounds(p);
    const original = await readFile(project(), 'utf8'),
      id = await activeSheetId(p);
    assert.equal(await button(p, 'Project pages').getAttribute('aria-pressed'), 'true');
    assert.equal(
      await p.getByRole('navigation', { name: 'Project pages', exact: true }).count(),
      1,
    );
    assert.equal(await pages(p).locator('.project-root').count(), 1);
    assert.equal(await pages(p).locator('[data-document]').count(), 0);
    assert.equal(await sheet(p, id).getAttribute('aria-current'), 'page');
    const branch = pages(p).locator('.project-root');
    await branch.locator(':scope > summary').click();
    assert.equal(await branch.evaluate((n) => n.open), false);
    await mode(p, 'electrical');
    const anchor = 'anchor:00000000000000000000000000000001';
    await electrical(p).locator(`[data-object="${anchor}"]`).click();
    assert.equal(
      await electrical(p)
        .locator(`button[data-object="${anchor}"]`)
        .evaluate((n) => n === document.activeElement),
      true,
    );
    assert.equal(await p.locator(`svg.drawing [data-object="${anchor}"].selected`).count(), 1);
    const source = electrical(p).locator(
      'details[data-object="subsystem:0000000000000000000000000000000a"]',
    );
    await source.locator(':scope > summary').click({ position: { x: 3, y: 12 } });
    const sourceOpen = await source.evaluate((n) => n.open);
    await mode(p, 'pages');
    assert.equal(await branch.evaluate((n) => n.open), false);
    assert.equal(await p.locator(`svg.drawing [data-object="${anchor}"].selected`).count(), 1);
    await mode(p, 'electrical');
    assert.equal(await source.evaluate((n) => n.open), sourceOpen);
    await p.locator('.canvas').focus();
    await p.keyboard.press(`${process.platform === 'darwin' ? 'Meta' : 'Control'}+Shift+p`);
    await p
      .getByRole('textbox', { name: 'Search commands', exact: true })
      .fill('workspace.explorer.pages');
    await p.locator('.palette .palette-item').click();
    await pages(p).waitFor();
    await mode(p, 'electrical');
    await p
      .locator('.menu')
      .filter({ has: p.locator('summary', { hasText: /^View$/ }) })
      .locator('summary')
      .click();
    await p.locator('.menu-popup button[data-action="workspace.explorer.pages"]').click();
    await pages(p).waitFor();
    await branch.locator(':scope > summary').click();
    await sheet(p, id).focus();
    await p.keyboard.press('Enter');
    assert.equal(await activeSheetId(p), id);
    assert.deepEqual(await bounds(p), before);
    assert.doesNotMatch(await p.title(), /^●/);
    assert.equal(await readFile(project(), 'utf8'), original);
    await p.screenshot({ path: resolve(root, 'target/ui/page-explorer.png') });
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Electrical global labels retain project net identities across rename, undo and reopen', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    try {
      const tree = electrical(p);
      const branch = tree.locator('details[data-node="global-labels"]');
      assert.equal(
        await tree.locator(':scope > :first-child').getAttribute('data-node'),
        'global-labels',
      );
      const open = () => branch.getByRole('button', { name: 'Manage named nets…' }).click();
      const dialog = p.getByRole('dialog', { name: 'Manage named nets' });
      const name = dialog.getByRole('textbox', { name: 'Net name' });
      const submit = (label) => dialog.getByRole('button', { name: label, exact: true }).click();
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      await p.getByRole('button', { name: 'Manage named nets…', exact: true }).click();
      await name.fill('  PUMP_ENABLE  ');
      await submit('Create net');
      await dialog.waitFor({ state: 'hidden' });
      const row = branch.locator('[data-net]').filter({ hasText: 'PUMP_ENABLE' });
      const id = await row.getAttribute('data-net');
      await open();
      await name.fill('PUMP_ENABLE');
      await submit('Create net');
      await until(async () =>
        (await dialog.getByRole('alert').innerText()).includes('already exists'),
      );
      await dialog.getByRole('combobox').selectOption(id);
      await name.fill('DRIVE_ENABLE');
      await submit('Rename net');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 45);
      assert.deepEqual(saved.named_nets, [{ id, name: 'DRIVE_ENABLE' }]);
      await replaceProject(saved);
      await p.reload();
      await mode(p, 'electrical');
      assert.equal(await branch.locator(`[data-net="${id}"]`).innerText(), 'DRIVE_ENABLE');
      await open();
      await dialog.getByRole('combobox').selectOption(id);
      await submit('Delete net');
      await dialog.waitFor({ state: 'hidden' });
      assert.equal(await branch.locator('[data-net]').count(), 0);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await branch.locator(`[data-net="${id}"]`).innerText(), 'DRIVE_ENABLE');
      await pressAction(p, 'Redo', 'Redo complete');
      assert.equal(await branch.locator('[data-net]').count(), 0);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Point-first global label placement cycles, completes and browses project nets', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    try {
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      const tool = p.getByRole('button', { name: 'Global labels', exact: true });
      const placer = p.getByRole('dialog', { name: 'Place global label' });
      const input = placer.getByRole('combobox', { name: 'Net name' });
      const pick = async (n) => {
        await placer.waitFor();
        const box = await placer.boundingBox();
        await p.mouse.click(box.x + box.width * (0.35 + n * 0.07), box.y + box.height * 0.79);
        await input.waitFor();
      };
      await tool.click();
      for (const [n, name] of ['PUMP_A', 'PUMP_B'].entries()) {
        await pick(n);
        await input.fill(name);
        await input.press('Enter');
        await input.waitFor({ state: 'hidden' });
      }
      await pick(2);
      await input.fill('pump');
      assert.deepEqual(await placer.getByRole('option').allTextContents(), ['PUMP_A', 'PUMP_B']);
      await input.press('Shift');
      await input.press('Tab');
      assert.equal(await input.inputValue(), 'PUMP_B');
      await input.press('Enter');
      await input.waitFor({ state: 'hidden' });
      await pick(3);
      await input.fill('unused');
      await placer.getByRole('button', { name: 'Browse project nets' }).click();
      await placer.getByRole('option', { name: 'PUMP_A' }).click();
      assert.equal(await input.inputValue(), 'PUMP_A');
      await input.press('Enter');
      await input.waitFor({ state: 'hidden' });
      await pick(4);
      await input.fill('CANCELLED');
      await p.keyboard.press('Escape');
      await placer.waitFor({ state: 'hidden' });
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.deepEqual(saved.named_nets.map((n) => n.name).sort(), ['PUMP_A', 'PUMP_B']);
      assert.equal(saved.global_labels.length, 4);
      for (const n of saved.named_nets)
        assert.equal(saved.global_labels.filter((l) => l.net === n.id).length, 2);
      for (let i = 0; i < 3; i++) await pressAction(p, 'Undo', 'Undo complete');
      await pressAction(p, 'Save project', 'Project saved');
      const undone = JSON.parse(await readFile(project(), 'utf8'));
      assert.deepEqual(
        undone.named_nets.map((n) => n.name),
        ['PUMP_A'],
      );
      assert.equal(undone.global_labels.length, 1);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Placed global labels attach to routed wires and survive project reopen and removal undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    try {
      const point = await p
        .locator('svg.drawing [data-object^="route:"] .ink')
        .first()
        .evaluate((line) => {
          const a = line.points.getItem(0),
            b = line.points.getItem(1);
          return [(a.x + b.x) / 2, (a.y + b.y) / 2];
        });
      await placeTestLabel(p, point, 'PUMP_RUN');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 46);
      const [label] = saved.global_labels;
      assert.equal(label.attachment.kind, 'wire');
      await replaceProject(saved);
      await p.reload();
      await p.locator(`[data-global-label="${label.id}"]`).waitFor();
      await mode(p, 'electrical');
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      await p.getByRole('button', { name: 'Manage named nets…', exact: true }).click();
      const dialog = p.getByRole('dialog', { name: 'Manage named nets' });
      await dialog.getByRole('combobox', { name: 'Net', exact: true }).selectOption(label.net);
      await dialog
        .getByRole('combobox', { name: 'Placement on this sheet', exact: true })
        .selectOption(label.id);
      await dialog.getByRole('button', { name: 'Remove label' }).click();
      await dialog.waitFor({ state: 'hidden' });
      assert.equal(await p.locator('[data-global-label]').count(), 0);
      await pressAction(p, 'Save project', 'Project saved');
      assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')).named_nets ?? [], []);
      await pressAction(p, 'Undo', 'Undo complete');
      await p.locator(`[data-global-label="${label.id}"]`).waitFor();
      const reposition = async () => {
        await p.getByRole('button', { name: 'Manage named nets…', exact: true }).click();
        await dialog.getByRole('combobox', { name: 'Net', exact: true }).selectOption(label.net);
        await dialog
          .getByRole('combobox', { name: 'Placement on this sheet', exact: true })
          .selectOption(label.id);
        await dialog.getByRole('button', { name: 'Reposition label…' }).click();
      };
      await reposition();
      const placer = p.getByRole('dialog', { name: 'Place global label' });
      await placer.waitFor();
      await p.keyboard.press('Escape');
      await placer.waitFor({ state: 'hidden' });
      await reposition();
      const box = await placer.boundingBox();
      await p.mouse.click(box.x + box.width * 0.6, box.y + box.height * 0.8);
      await placer.waitFor({ state: 'hidden' });
      await pressAction(p, 'Save project', 'Project saved');
      const [moved] = JSON.parse(await readFile(project(), 'utf8')).global_labels;
      assert.equal(moved.attachment.kind, 'free');
      assert.equal(moved.id, label.id);
      const tag = p.locator(`[data-global-label="${label.id}"]`);
      await tag.click();
      const properties = p.getByRole('form', { name: 'Global label properties' });
      await properties.waitFor();
      assert.ok((await properties.innerText()).includes('Free label'));
      assert.equal(await tag.getAttribute('aria-pressed'), 'true');
      await tag.dblclick();
      const name = properties.getByRole('combobox', { name: 'Net name' });
      assert.ok(
        await name.evaluate(
          (input) =>
            input === document.activeElement &&
            input.selectionEnd - input.selectionStart === input.value.length,
        ),
      );
      await p.keyboard.type('PUMP_RETURN');
      await name.press('Enter');
      await until(async () => (await tag.textContent()) === 'PUMP_RETURN');
      await pressAction(p, 'Save project', 'Project saved');
      const renamed = JSON.parse(await readFile(project(), 'utf8'));
      assert.deepEqual(
        renamed.named_nets.map((n) => n.name),
        ['PUMP_RETURN'],
      );
      assert.equal(renamed.global_labels[0].id, label.id);
      await pressAction(p, 'Undo', 'Undo complete');
      await until(async () => (await tag.textContent()) === 'PUMP_RUN');
      const rect = await tag.boundingBox();
      await p.mouse.move(rect.x + rect.width / 2, rect.y + rect.height / 2);
      await p.mouse.down();
      await p.mouse.move(rect.x - 30, rect.y - 30, { steps: 6 });
      await p.mouse.up();
      await until(async () => {
        const b = await tag.boundingBox();
        return b && Math.abs(rect.x - b.x) > 15;
      });
      await pressAction(p, 'Save project', 'Project saved');
      const [dragged] = JSON.parse(await readFile(project(), 'utf8')).global_labels;
      assert.notDeepEqual(dragged.attachment, moved.attachment);
      const edge = await tag.boundingBox();
      await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
      await p.locator('svg.drawing[data-wire-tool]').waitFor();
      await p.mouse.click(edge.x - 65, edge.y + 20);
      const pin = tag.locator('.global-label-pin');
      const pinFill = () => pin.getAttribute('fill');
      const openFill = await pinFill();
      assert.equal(openFill, 'var(--paper)');
      await pin.hover();
      const halo = p.locator('.wire-connector-target[data-connection-kind="global_label"]');
      await halo.waitFor();
      const centre = async (node) =>
        node.evaluate((circle) => {
          const p = new DOMPoint(circle.cx.baseVal.value, circle.cy.baseVal.value).matrixTransform(
            circle.getScreenCTM(),
          );
          return [p.x, p.y];
        });
      assert.deepEqual(await centre(pin), await centre(halo));
      await pin.click();
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      await pressAction(p, 'Save project', 'Project saved');
      const [connected] = JSON.parse(await readFile(project(), 'utf8')).global_labels;
      assert.equal(connected.attachment.kind, 'wire');
      assert.equal(connected.attachment.along, 10000);
      assert.equal(await pinFill(), 'var(--paper-ink)');
      await pressAction(p, 'Undo', 'Undo complete');
      await pressAction(p, 'Save project', 'Project saved');
      assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')).global_labels, [dragged]);
      assert.equal(await pinFill(), openFill);
      await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
      await tag.click();
      await p.mouse.click(edge.x - 65, edge.y + 20);
      await p.keyboard.press('Enter');
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      await pressAction(p, 'Save project', 'Project saved');
      const [fromTag] = JSON.parse(await readFile(project(), 'utf8')).global_labels;
      assert.equal(fromTag.attachment.kind, 'wire');
      assert.equal(fromTag.attachment.along, 0);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Sheet menu renames an inactive sheet and preserves its drawing number', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      const target = await activeSheetId(p);
      const active = await cover(p);
      const previous = await sheet(p, target).innerText();
      await sheet(p, target).click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Sheet menu' })
        .getByRole('button', { name: 'Rename sheet…' })
        .click();
      const title = field(p, 'Sheet title');
      await until(async () => title.evaluate((node) => node === document.activeElement));
      const number = await field(p, 'Drawing number').inputValue();
      await title.fill('Control wiring');
      await until(async () => !(await control(p, 'Apply sheet').isDisabled()));
      await control(p, 'Apply sheet').click();
      await dialog(p).waitFor({ state: 'hidden' });
      await until(async () => (await sheet(p, target).innerText()).includes('Control wiring'));
      assert.ok((await sheet(p, target).innerText()).includes(number));
      assert.equal(await activeSheetId(p), active);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await sheet(p, target).innerText(), previous);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Sheet menu deletion of the last sheet offers undo from the empty workspace', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      const target = await activeSheetId(p);
      const label = await sheet(p, target).innerText();
      const undo = p.getByRole('button', { name: 'Undo sheet deletion', exact: true });
      assert.equal(await undo.isVisible(), false);
      await sheet(p, target).click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Sheet menu' })
        .getByRole('button', { name: 'Delete sheet' })
        .click();
      await undo.waitFor();
      assert.equal(await pages(p).locator('button[data-sheet]').count(), 0);
      await undo.click();
      await sheet(p, target).waitFor();
      assert.equal(await sheet(p, target).innerText(), label);
      assert.equal(await activeSheetId(p), target);
      assert.equal(await undo.isVisible(), false);
      await pressAction(p, 'Redo', 'Redo complete');
      await undo.waitFor();
      assert.equal(await sheet(p, target).count(), 0);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Sheet menu deletes the targeted inactive sheet with undo and redo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      const target = await activeSheetId(p);
      const active = await cover(p);
      const order = () =>
        pages(p)
          .locator('button[data-sheet]')
          .evaluateAll((rows) => rows.map((row) => row.dataset.sheet));
      const before = await order();
      await sheet(p, target).click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Sheet menu' })
        .getByRole('button', { name: 'Delete sheet' })
        .click();
      await until(async () => !(await order()).includes(target));
      assert.equal(await activeSheetId(p), active);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual(await order(), before);
      await pressAction(p, 'Redo', 'Redo complete');
      assert.deepEqual(
        await order(),
        before.filter((id) => id !== target),
      );
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Sheet menu copies the targeted page beside its source with one undo and redo', async () => {
    const savedProject = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      const source = await activeSheetId(p);
      const other = await cover(p);
      const menu = p.getByRole('dialog', { name: 'Sheet menu', exact: true });
      const order = () =>
        pages(p)
          .locator('button[data-sheet]')
          .evaluateAll((nodes) => nodes.map((n) => n.dataset.sheet));
      const before = await order();
      await sheet(p, source).click({ button: 'right' });
      await menu.waitFor();
      assert.equal(await activeSheetId(p), other);
      await p.keyboard.press('Escape');
      await menu.waitFor({ state: 'hidden' });
      assert.deepEqual(await order(), before);
      await sheet(p, source).focus();
      await p.keyboard.press('Shift+F10');
      await menu.getByRole('button', { name: 'Duplicate sheet', exact: true }).click();
      await until(async () => (await order()).length === before.length + 1);
      const after = await order();
      const copy = after[before.indexOf(source) + 1];
      assert.ok(!before.includes(copy));
      await until(async () => (await activeSheetId(p)) === copy);
      const saved = await p.evaluate(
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
      const original = saved.sheets.find((s) => s.id === source);
      const duplicate = saved.sheets.find((s) => s.id === copy);
      assert.notEqual(duplicate.number, original.number);
      assert.deepEqual(duplicate, {
        ...original,
        id: copy,
        number: duplicate.number,
        title: original.title + ' (copy)',
      });
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual(await order(), before);
      await pressAction(p, 'Redo', 'Redo complete');
      assert.deepEqual(await order(), after);
    } finally {
      await p.close();
      await replaceProject(savedProject);
    }
  });
  test('Pages folders group drawings, accept a pasted sheet and survive a project reopen', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    let p = await page({ electrical: false });
    try {
      const id = await activeSheetId(p);
      const menu = p.getByRole('dialog', { name: 'Sheet menu', exact: true });
      const file = async (path) => {
        await sheet(p, id).click({ button: 'right' });
        await menu.getByRole('button', { name: 'Move to folder…' }).click();
        const dialog = p.getByRole('dialog', { name: 'Move to folder', exact: true });
        await dialog.getByRole('combobox', { name: 'Folder', exact: true }).fill(path);
        await dialog.getByRole('button', { name: 'Move sheet', exact: true }).click();
        return dialog;
      };
      const spare = pages(p).locator('[data-folder="Spare"]');
      const tree = pages(p);
      const box = await tree.boundingBox();
      const blank = { x: 40, y: box.height - 10 };
      await tree.click({ button: 'right', position: blank });
      const backgroundMenu = p.getByRole('dialog', { name: 'Project menu' });
      assert.ok(await backgroundMenu.getByRole('button', { name: 'Paste sheet' }).isDisabled());
      assert.ok(await backgroundMenu.getByRole('button', { name: 'Schematic sheet…' }).isVisible());
      await p
        .getByRole('dialog', { name: 'Project menu' })
        .getByRole('button', { name: 'New folder…' })
        .click();
      const create = p.getByRole('dialog', { name: 'New folder', exact: true });
      await create.getByRole('textbox', { name: 'Folder name' }).fill('Spare');
      await create.getByRole('button', { name: 'Create folder' }).click();
      await spare.waitFor();
      await sheet(p, id).dragTo(spare.locator(':scope > summary'));
      await spare.locator('button[data-sheet]').waitFor();
      const rootSheet = tree.locator(`.project-root > button[data-sheet="${id}"]`);
      await sheet(p, id).dragTo(tree, { targetPosition: blank });
      await rootSheet.waitFor();
      await pressAction(p, 'Undo', 'Undo complete');
      await spare.locator('button[data-sheet]').waitFor();
      await sheet(p, id).dragTo(tree.locator('.project-root > summary'));
      await rootSheet.waitFor();
      await spare.locator('summary').click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Folder menu' })
        .getByRole('button', { name: 'Remove empty folder' })
        .click();
      await spare.waitFor({ state: 'detached' });
      await pressAction(p, 'Undo', 'Undo complete');
      const invalid = await file('Controls//Power');
      await until(async () => (await invalid.getByRole('alert').innerText()).includes('empty'));
      await invalid.getByRole('button', { name: 'Cancel' }).click();
      await file('Controls/Power');
      const group = () => pages(p).locator('[data-folder="Controls/Power"]');
      await group().locator('[data-sheet]').waitFor();
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await group().count(), 0);
      await pressAction(p, 'Redo', 'Redo complete');
      await sheet(p, id).click({ button: 'right' });
      await menu.getByRole('button', { name: 'Copy sheet' }).click();
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('choose Paste sheet'),
      );
      await group().locator(':scope > summary').click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Folder menu' })
        .getByRole('button', { name: 'Paste sheet' })
        .click();
      await until(async () => (await group().locator('[data-sheet]').count()) === 2);
      await until(async () => (await activeSheetId(p)) !== id);
      const activeCopy = await activeSheetId(p);
      await file('');
      await until(async () => (await group().locator('[data-sheet]').count()) === 1);
      assert.notEqual(activeCopy, id);
      assert.equal(await activeSheetId(p), activeCopy);
      await pressAction(p, 'Undo', 'Undo complete');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 43);
      assert.equal(saved.sheets.filter((s) => s.folder === 'Controls/Power').length, 2);
      await p.close();
      await replaceProject(saved);
      p = await page({ electrical: false });
      assert.equal(await pages(p).locator('[data-folder="Spare"]').count(), 1);
      assert.equal(await group().locator('[data-sheet]').count(), 2);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Pages tree pastes a copied sheet after a page and into document and project branches', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const data = structuredClone(original);
    const primary = data.drawing_documents[0];
    const empty = {
      ...primary,
      id: 'f'.repeat(32),
      number: 'DEST',
      title: 'Paste destination',
      sheets: [],
    };
    data.drawing_documents.push(empty);
    await replaceProject(data);
    const p = await page({ electrical: false });
    try {
      const source = await activeSheetId(p);
      const before = pages(p).locator('button[data-sheet]');
      const n = await before.count();
      const menu = p.getByRole('dialog', { name: 'Sheet menu', exact: true });
      await sheet(p, source).click({ button: 'right' });
      assert.equal(
        await menu.getByRole('button', { name: 'Paste sheet', exact: true }).isDisabled(),
        true,
      );
      await menu.getByRole('button', { name: 'Copy sheet', exact: true }).click();
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('choose Paste sheet'),
      );
      assert.equal(await before.count(), n);
      const branch = pages(p).locator(`[data-document="${empty.id}"]`);
      await branch.locator('summary').first().click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Document menu' })
        .getByRole('button', { name: 'Paste sheet' })
        .click();
      const copies = branch.locator('button[data-sheet]');
      await until(async () => (await copies.count()) === 1);
      const first = await copies.first().getAttribute('data-sheet');
      await sheet(p, first).click({ button: 'right' });
      await menu.getByRole('button', { name: 'Paste sheet', exact: true }).click();
      await until(async () => (await copies.count()) === 2);
      assert.equal(await copies.first().getAttribute('data-sheet'), first);
      await pages(p).locator('.project-root > summary').click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Project menu' })
        .getByRole('button', { name: 'Paste sheet' })
        .click();
      const main = pages(p).locator(`[data-document="${primary.id}"] button[data-sheet]`);
      await until(async () => (await main.count()) === primary.sheets.length + 1);
      const pasted = await main.last().getAttribute('data-sheet');
      assert.ok(!primary.sheets.includes(pasted));
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await sheet(p, pasted).count(), 0);
      await pressAction(p, 'Redo', 'Redo complete');
      assert.equal(await sheet(p, pasted).count(), 1);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('page clicks and context menus share sheet identity; draft guards prevent retarget and undo updates the tree', async () => {
    const p = await page({ electrical: false }),
      original = await activeSheetId(p);
    const id = await cover(p);
    await sheet(p, id).click();
    await until(async () => (await activeSheetId(p)) === id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(await activeSheetId(p), id);
    assert.equal(await sheet(p, id).getAttribute('aria-current'), 'page');
    assert.equal(await button(p, 'Create annotation · T').isDisabled(), true);
    await sheet(p, id).click({ button: 'right' });
    const sheetMenu = p.getByRole('dialog', { name: 'Sheet menu', exact: true });
    assert.equal(await p.getByRole('dialog', { name: 'Sheets and paper' }).isVisible(), false);
    await sheetMenu.getByRole('button', { name: 'Sheet properties…' }).click();
    await dialog(p).waitFor();
    assert.equal(await dialog(p).getByRole('combobox', { name: 'Edit sheet' }).inputValue(), id);
    await control(p, 'Close').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await sheet(p, original).click();
    await until(async () => (await activeSheetId(p)) === original);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    await p.locator('.canvas').focus();
    await p.keyboard.press('t');
    const text = p.getByRole('textbox', { name: 'Annotation text', exact: true });
    await text.waitFor();
    await text.fill('Unfinished sheet draft');
    await until(
      async () =>
        (await p.locator('svg.drawing .move-preview[data-object^="label:"]').count()) === 1,
    );
    assert.equal(await sheet(p, id).isDisabled(), true);
    assert.equal(await button(p, 'Electrical explorer').isDisabled(), true);
    await sheet(p, id).dispatchEvent('click');
    await sheet(p, id).dispatchEvent('contextmenu');
    assert.equal(await activeSheetId(p), original);
    assert.equal(await dialog(p).isVisible(), false);
    assert.equal(await text.inputValue(), 'Unfinished sheet draft');
    await text.press('Escape');
    await until(async () => !(await sheet(p, id).isDisabled()));
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await sheet(p, id).count(), 0);
    assert.doesNotMatch(await p.title(), /^●/);
    await pressAction(p, 'Redo', 'Redo complete');
    assert.equal(await sheet(p, id).count(), 1);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('real document groups preserve explicit membership order, empty packages and literal long titles across refresh', async () => {
    const data = JSON.parse(await readFile(project(), 'utf8'));
    const source = data.sheets[0],
      doc = data.drawing_documents[0];
    const clone = {
      ...source,
      id: 'a'.repeat(32),
      number: 'COVER',
      title: 'Cover <literal>\nSecond line',
      placement: null,
    };
    data.sheets.push(clone);
    doc.title = 'Main package';
    data.drawing_documents.push({
      ...doc,
      id: 'b'.repeat(32),
      number: 'AUX',
      title: 'Service\n' + 'Long title '.repeat(30),
      sheets: [clone.id],
    });
    data.drawing_documents.push({
      ...doc,
      id: 'c'.repeat(32),
      number: 'EMPTY',
      title: 'Empty package',
      sheets: [],
    });
    await replaceProject(data);
    const p = await page({ electrical: false }),
      before = await bounds(p);
    assert.equal(await pages(p).locator('[data-document]').count(), 3);
    assert.equal(
      await pages(p).locator(`[data-document="${doc.id}"] [data-sheet="${source.id}"]`).count(),
      1,
    );
    assert.equal(
      await pages(p)
        .locator(`[data-document="${'b'.repeat(32)}"] [data-sheet="${clone.id}"]`)
        .count(),
      1,
    );
    assert.equal(
      await pages(p)
        .locator(`[data-document="${'c'.repeat(32)}"]`)
        .getByText('No sheets in this document.', { exact: true })
        .count(),
      1,
    );
    assert.equal(await pages(p).locator('literal').count(), 0);
    await sheet(p, clone.id).focus();
    await p.keyboard.press('Enter');
    await until(async () => (await activeSheetId(p)) === clone.id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(await activeSheetId(p), clone.id);
    await mode(p, 'electrical');
    assert.equal(await electrical(p).getByText('FUNCTIONAL STRUCTURE', { exact: true }).count(), 1);
    await mode(p, 'pages');
    assert.equal(await sheet(p, clone.id).getAttribute('aria-current'), 'page');
    assert.deepEqual(await bounds(p), before);
    assert.doesNotMatch(await p.title(), /^●/);
    await p.setViewportSize({ width: 960, height: 640 });
    const rect = await bounds(p);
    assert.ok(rect.width > 0 && rect.x + rect.width <= 960);
    assert.equal(
      await p.locator('.workspace').evaluate((n) => n.scrollWidth > n.clientWidth),
      false,
    );
    await p.screenshot({ path: resolve(root, 'target/ui/document-explorer.png') });
    assert.deepEqual(p.errors, []);
    await p.close();
    const sole = {
      ...data,
      drawing_documents: [{ ...data.drawing_documents[1], sheets: [clone.id, source.id] }],
    };
    await replaceProject(sole);
    const single = await page({ electrical: false });
    assert.equal(await pages(single).locator('[data-document]').count(), 1);
    assert.deepEqual(
      await pages(single)
        .locator('button[data-sheet]')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.sheet)),
      [clone.id, source.id],
    );
    assert.deepEqual(single.errors, []);
    await single.close();
  });
}
