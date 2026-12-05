import { openSymbolEditor } from './symbol-fixture.mjs';
import { clickCommand, commandControl, menuCommand } from './command-surface.mjs';
/** Common text attributes and two-point tools reach real independent Rust controllers. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSharedTextDrawing({
  page,
  button,
  until,
  project,
  replaceProject,
  baseline,
  root,
  pressAction,
}) {
  const ready = async (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
  async function screen(svg, x, y) {
    return svg.evaluate(
      (node, [x, y]) => {
        const p = new DOMPoint(x, y).matrixTransform(node.getScreenCTM());
        return { x: p.x, y: p.y };
      },
      [x, y],
    );
  }
  const state = (ink) =>
    ink.evaluate((node) =>
      Object.fromEntries(
        ['font-family', 'font-weight', 'font-style', 'fill', 'text-anchor'].map((key) => [
          key,
          node.getAttribute(key),
        ]),
      ),
    );
  function nextSheetShape(p) {
    return p.waitForResponse((response) => {
      const request = response.request();
      return (
        request.url().endsWith('/bridge') &&
        request.method() === 'POST' &&
        request.postDataJSON().type === 'begin_path'
      );
    });
  }
  test('standalone sheet text shares all seven attributes, preserves literal braces and round-trips exact history', async () => {
    const fixture = structuredClone(baseline());
    fixture.drawing.styles.push({
      id: '00000000000000000000000000000123',
      name: 'Panel lettering',
      role: 'text',
      values: { font: 'Verdana' },
    });
    await replaceProject(fixture);
    const p = await page();
    const id = 'label:00000000000000000000000000000001';
    await p.locator(`.tree-item[data-object="${id}"]`).click();
    await until(
      async () => (await p.getByRole('button', { name: 'Text bold', exact: true }).count()) === 1,
    );
    const ink = p.locator(`svg [data-object="${id}"] text.ink`);
    const height = p.getByRole('spinbutton', { name: /^Text height/ });
    const originalHeight = await ink.getAttribute('font-size');
    await height.press('ArrowUp');
    await until(
      async () => Number(await ink.getAttribute('font-size')) === Number(originalHeight) + 0.1,
    );
    await height.press('Escape');
    await until(async () => (await ink.getAttribute('font-size')) === originalHeight);
    const style = p.getByRole('combobox', { name: 'Text style', exact: true });
    await style.selectOption({ label: 'Panel lettering' });
    await until(async () => (await ink.getAttribute('font-family')) === 'Verdana');
    await pressAction(p, 'Undo', 'Undo complete');
    await p.getByRole('button', { name: 'Text bold', exact: true }).click();
    await until(
      async () => Number(await ink.evaluate((node) => getComputedStyle(node).fontWeight)) >= 700,
    );
    await ready(p);
    await p.getByRole('button', { name: 'Text italic', exact: true }).click();
    await until(async () => (await ink.getAttribute('font-style')) === 'italic');
    await ready(p);
    await p.getByRole('button', { name: 'Text horizontal alignment: right', exact: true }).click();
    await until(async () => (await ink.getAttribute('text-anchor')) === 'end');
    await ready(p);
    await p.getByRole('button', { name: 'Text vertical alignment: bottom', exact: true }).click();
    await ready(p);
    await p.getByLabel('Choose Text colour', { exact: true }).click();
    const colour = p.getByRole('textbox', { name: 'Text colour', exact: true });
    await colour.fill('rgb(18, 52, 86)');
    await colour.press('Enter');
    await until(
      async () => (await ink.evaluate((node) => getComputedStyle(node).fill)) === 'rgb(18, 52, 86)',
    );
    await ready(p);
    await p
      .getByRole('combobox', { name: 'Font family choices', exact: true })
      .selectOption('serif');
    await ready(p);
    const text = p.locator('[data-property="drawing_text"] textarea');
    await text.fill('Literal {{project.title}}\nSecond line');
    await text.press('Control+Enter');
    await until(
      async () =>
        (await ink.getAttribute('aria-label')) === 'Literal {{project.title}}\nSecond line',
    );
    await ready(p);
    const before = await state(ink);
    await pressAction(p, 'Save project', 'Project saved');
    const stored = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(stored.schema_version, 16);
    assert.equal(stored.drawing.labels[0].appearance.overrides.text_format.vertical, 'bottom');
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Redo', 'Redo complete');
    assert.deepEqual(await state(ink), before);
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    assert.deepEqual(await state(ink), before);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('editing one mixed annotation axis preserves each other coordinate through undo', async () => {
    const fixture = structuredClone(baseline());
    const a = fixture.drawing.labels[0],
      b = structuredClone(a);
    b.id = '00000000000000000000000000000142';
    b.position_um = [32123, -45234];
    fixture.drawing.labels.push(b);
    await replaceProject(fixture);
    const p = await page({ units: 'mm' });
    try {
      await p.locator(`.tree-item[data-object="label:${a.id}"]`).click();
      await p.locator(`.tree-item[data-object="label:${b.id}"]`).click({ modifiers: ['Shift'] });
      const x = p.getByRole('spinbutton', { name: 'X (mm)', exact: true });
      await until(async () => (await x.getAttribute('placeholder')) === 'Mixed');
      await x.fill('-0.123');
      await x.press('Enter');
      await until(
        async () =>
          (await x.inputValue()) === '-0.123' &&
          !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      await pressAction(p, 'Save project', 'Project saved');
      const labels = JSON.parse(await readFile(project(), 'utf8')).drawing.labels;
      assert.deepEqual(
        labels.map((label) => label.position_um),
        [
          [-123, a.position_um[1]],
          [-123, b.position_um[1]],
        ],
      );
      await pressAction(p, 'Undo', 'Undo complete');
      await until(async () => (await x.getAttribute('placeholder')) === 'Mixed');
    } finally {
      await p.close();
    }
  });
  test('template artwork and table contents use the same text attributes and literal/variable editor', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    const editor = p.getByRole('region', { name: 'Drawing template editor', exact: true });
    await editor.waitFor();
    const ribbon = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await clickCommand(p, 'New template', ribbon);
    await ready(p);
    await clickCommand(p, 'Draw template text', ribbon);
    const svg = editor.locator('.template-preview');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'text');
    const at = await screen(svg, 30, 40);
    await p.mouse.click(at.x, at.y);
    const inline = editor.getByRole('region', { name: 'Place template text', exact: true });
    await inline
      .getByRole('textbox', { name: 'Text and variables', exact: true })
      .fill('Shared\n{{project.title}}');
    await inline.getByRole('button', { name: 'Place text', exact: true }).click();
    await inline.waitFor({ state: 'hidden' });
    await ready(p);
    const ink = editor.locator('[data-template-graphic] text');
    for (const key of ['bold', 'italic']) {
      await editor.getByRole('button', { name: `Artwork ${key}`, exact: true }).click();
      await until(
        async () => (await ink.getAttribute(key === 'bold' ? 'font-weight' : 'font-style')) === key,
      );
      await ready(p);
    }
    await editor
      .getByRole('button', { name: 'Artwork horizontal alignment: right', exact: true })
      .click();
    await until(async () => (await ink.getAttribute('text-anchor')) === 'end');
    await ready(p);
    await editor
      .getByRole('button', { name: 'Artwork vertical alignment: bottom', exact: true })
      .click();
    await ready(p);
    assert.equal(
      await editor.getByRole('textbox', { name: 'Text and variables', exact: true }).inputValue(),
      'Shared\n{{project.title}}',
    );
    await editor.locator('.template-structure [data-template-cell]').first().click();
    for (const name of ['Caption', 'Content']) {
      assert.equal(
        await editor.getByRole('button', { name: `${name} bold`, exact: true }).count(),
        1,
      );
      assert.equal(await editor.getByLabel(`Choose ${name} colour`, { exact: true }).count(), 1);
    }
    await editor.getByRole('button', { name: 'Content bold', exact: true }).click();
    await ready(p);
    assert.equal(
      await editor
        .locator('.template-preview .frame-cell text.frame-value')
        .first()
        .getAttribute('font-weight'),
      'bold',
    );
    await p.screenshot({ path: resolve(root, 'target/ui/shared-text-attributes.png') });
    await clickCommand(p, 'Discard template draft', ribbon);
    await editor.waitFor({ state: 'hidden' });
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  for (const workspace of ['symbol', 'template']) {
    test(workspace + ' repeated rectangles keep separate draft undo steps', async () => {
      await replaceProject(structuredClone(baseline()));
      const p = await page({ electrical: false });
      try {
        await p.getByRole('tab', { name: 'Library', exact: true }).click();
        if (workspace === 'symbol') await openSymbolEditor(p);
        else {
          await button(p, 'Drawing templates').click();
          await clickCommand(
            p,
            'New template',
            p.getByRole('tabpanel', { name: 'Template', exact: true }),
          );
        }
        const svg = p.locator('svg.' + workspace + '-preview:visible');
        const active =
          workspace === 'symbol'
            ? p.locator('#symbol-editor-panel[data-tool="rectangle"]')
            : p.locator('svg[data-artwork-tool="rectangle"]');
        await button(p, 'Draw ' + workspace + ' rectangle').click();
        await active.waitFor();
        const toolButton = button(p, 'Draw ' + workspace + ' rectangle');
        assert.equal(await toolButton.getAttribute('aria-pressed'), 'true');
        assert.equal(await p.getByRole('checkbox', { name: 'Keep placing' }).count(), 0);
        const artwork = svg.locator(
          workspace === 'symbol'
            ? '.symbol-stroke[data-symbol-artwork]'
            : '[data-template-graphic]',
        );
        const before = await artwork.count();
        for (let i = 0; i < 2; i++) {
          const a = await screen(svg, workspace === 'symbol' ? 0 : 100, 15 + i * 4);
          const b = await screen(svg, workspace === 'symbol' ? 20 : 130, 25 + i * 4);

          const restarted = p.waitForResponse((response) => {
            const r = response.request();
            if (!r.url().endsWith('/bridge') || r.method() !== 'POST') return false;
            const body = r.postDataJSON();
            return workspace === 'symbol'
              ? body.type === 'symbol_pending' && body.gesture
              : body.type === 'template_geometry_preview' && body.values?.edit?.start === null;
          });
          await p.mouse.move(a.x, a.y);
          await p.mouse.down();
          await p.mouse.move(b.x, b.y, { steps: 4 });
          await p.mouse.up();
          await until(async () => (await artwork.count()) === before + i + 1);
          await restarted;
          await active.waitFor();
        }
        const a = await screen(svg, workspace === 'symbol' ? 0 : 100, 20);
        await p.mouse.click(a.x, a.y);
        await p.keyboard.press('Escape');
        await active.waitFor({ state: 'hidden' });
        assert.equal(await toolButton.getAttribute('aria-pressed'), 'false');
        const count = await artwork.count();
        assert.ok(count >= 2);
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(async () => (await artwork.count()) === count - 1);
        await menuCommand(p, 'Edit', 'drawing.shape.repeat');
        await active.waitFor();
        await p.keyboard.press('Escape');
        await active.waitFor({ state: 'hidden' });
        assert.equal(await artwork.count(), count - 1);
        assert.deepEqual(p.errors, []);
      } finally {
        await p.close();
      }
    });
  }
  test('sheet repeated shape placement retains completed rectangles when a partial third is cancelled', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    const svg = p.locator('svg.drawing');
    const shapes = svg.locator('.rectangle-artwork .ink');
    await button(p, 'Draw rectangle').click();
    const active = p.locator('svg[data-primitive-tool]');
    await active.waitFor();
    const rectangle = button(p, 'Draw rectangle');
    const select = p.locator('#ribbon-panel-drawing [data-tool="select"]');
    assert.equal(await select.getAttribute('aria-pressed'), 'false');
    for (let i = 0; i < 2; i++) {
      for (const [x, y] of [
        [20 + i * 25, 15],
        [35 + i * 25, 30],
      ]) {
        const point = await screen(svg, x, y);
        await p.mouse.click(point.x, point.y);
      }
      await until(
        async () =>
          (await shapes.count()) === i + 1 &&
          (await svg.getAttribute('data-primitive-tool')) === 'rectangle' &&
          !(await p.locator('.live-dimensions').count()),
      );
    }
    assert.equal(await rectangle.getAttribute('aria-pressed'), 'true');
    assert.notEqual(
      await rectangle.evaluate((node) => getComputedStyle(node).backgroundColor),
      await button(p, 'Draw circle').evaluate((node) => getComputedStyle(node).backgroundColor),
    );
    const third = await screen(svg, 25, 40);
    await p.mouse.click(third.x, third.y);
    await p.keyboard.press('Escape');
    await active.waitFor({ state: 'hidden' });
    assert.equal(await select.getAttribute('aria-pressed'), 'true');
    assert.equal(await rectangle.getAttribute('aria-pressed'), 'false');
    assert.equal(await shapes.count(), 2);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await shapes.count(), 1);
    assert.equal(await shapes.first().getAttribute('points'), '20,15 35,15 35,30 20,30 20,15');
    await button(p, 'Draw line').click();
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    await p.keyboard.press('Escape');
    await active.waitFor({ state: 'hidden' });
    await p.locator('.canvas:visible').focus();
    await p.keyboard.press('Shift+r');
    await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'rectangle');

    await p.keyboard.press('Escape');
    await active.waitFor({ state: 'hidden' });
    assert.equal(await shapes.count(), 1);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('sheet line/rectangle tools use shared click and reverse-drag gestures, delayed previews and one exact commit', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    const svg = p.locator('svg.drawing');
    let commits = 0;
    await p.route('**/bridge', async (route) => {
      const r = route.request().postDataJSON();
      if (r.type === 'commit_path') commits++;
      if (r.type === 'preview_path') await new Promise((resolve) => setTimeout(resolve, 60));
      await route.continue();
    });
    await button(p, 'Draw rectangle').click();
    await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'rectangle');
    const a = await screen(svg, 60, 35),
      b = await screen(svg, 20, 15);
    await p.mouse.move(a.x, a.y);
    await p.mouse.down();
    await p.mouse.move(b.x, b.y, { steps: 4 });
    const nextRect = nextSheetShape(p);
    await p.mouse.up();
    await nextRect;
    await svg.locator('[data-object^="polyline:"]').nth(0).waitFor();
    await p.locator('svg[data-primitive-tool="rectangle"]').waitFor();
    await p.keyboard.press('Escape');
    await ready(p);
    assert.equal(commits, 1);
    await pressAction(p, 'Save project', 'Project saved');
    let data = JSON.parse(await readFile(project(), 'utf8'));
    const rectangle = data.drawing.polylines.at(-1);
    assert.equal(rectangle.points_um.length, 5);
    assert.deepEqual(rectangle.points_um[0], rectangle.points_um[4]);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await svg.locator('[data-object^="polyline:"]').count(), 0);
    await pressAction(p, 'Redo', 'Redo complete');
    const edge = await screen(svg, 30, 35);
    await p.mouse.click(edge.x, edge.y);
    const east = svg.locator('[data-rectangle-grip="e"]');
    await east.waitFor();
    const originalPoints = await svg.locator('.rectangle-artwork .ink').getAttribute('points');
    const handle = await east.boundingBox();
    const destination = await screen(svg, 70, 25);
    await p.mouse.move(handle.x + handle.width / 2, handle.y + handle.height / 2);
    await p.mouse.down();
    await p.mouse.move(destination.x, destination.y, { steps: 4 });
    await p.mouse.up();
    await until(async () =>
      (await p.locator('.status-message').innerText()).includes('Property updated'),
    );
    const resized = await svg.locator('.rectangle-artwork .ink').getAttribute('points');
    const expected = originalPoints
      .split(' ')
      .map((point) => point.replace(/^60,/, '70,'))
      .join(' ');
    assert.notEqual(resized, originalPoints);
    assert.equal(resized, expected);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(
      await svg.locator('.rectangle-artwork .ink').getAttribute('points'),
      originalPoints,
    );
    const width = p.getByRole('spinbutton', { name: /^Rectangle width/ });
    await width.fill('55 mm');
    await width.press('Enter');
    await until(
      async () =>
        (await svg.locator('.rectangle-artwork .ink').getAttribute('points')) ===
        '20,15 75,15 75,35 20,35 20,15',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    const setback = p.getByRole('spinbutton', { name: /^Rectangle chamfer setback/ });
    await setback.fill('10 mm');
    await setback.press('Enter');
    assert.equal(
      await svg.locator('.rectangle-artwork .ink').getAttribute('points'),
      originalPoints,
    );
    await setback.fill('2 mm');
    await setback.press('Enter');
    const outline = svg.locator('[data-object="polyline:' + rectangle.id + '"] .ink');
    await until(
      async () =>
        (await outline.getAttribute('points')) ===
        '20,17 22,15 58,15 60,17 60,33 58,35 22,35 20,33 20,17',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await outline.getAttribute('points'), originalPoints);
    await button(p, 'Draw line').click();
    await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'line');
    const c = await screen(svg, -5, 25),
      d = await screen(svg, 15, 25);
    await p.mouse.click(c.x, c.y);
    await p.mouse.move(d.x, d.y);
    const nextLine = nextSheetShape(p);
    await p.mouse.click(d.x, d.y);
    await nextLine;
    // A horizontal line has a zero-height SVG bounding box.
    await svg.locator('[data-object^="polyline:"]').nth(1).waitFor({ state: 'attached' });
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    await p.keyboard.press('Escape');
    await ready(p);
    assert.equal(commits, 2);
    await pressAction(p, 'Save project', 'Project saved');
    data = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(
      data.drawing.polylines.find((path) => path.id !== rectangle.id).points_um.length,
      2,
    );
    const mid = await screen(svg, 5, 25);
    await p.mouse.click(mid.x, mid.y);
    const line = data.drawing.polylines.find((path) => path.id !== rectangle.id);
    const ink = svg.locator('[data-object="polyline:' + line.id + '"] .ink');
    const originalLine = await ink.getAttribute('points');
    const [startX, startY] = originalLine.split(' ')[0].split(',').map(Number);
    await p.getByRole('spinbutton', { name: /^Line length/ }).fill('10 mm');
    const angle = p.getByRole('spinbutton', { name: 'Line angle (°)' });
    await angle.fill('90');
    const endY = p.getByRole('spinbutton', { name: /^End Y/ });
    assert.equal(Number(await endY.getAttribute('aria-valuenow')), Number(await endY.inputValue()));
    await angle.press('Enter');
    await until(
      async () =>
        (await ink.getAttribute('points')) ===
        startX + ',' + startY + ' ' + startX + ',' + (startY - 10),
    );
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await ink.getAttribute('points'), originalLine);
    await p.mouse.click(mid.x, mid.y);
    await p.getByRole('button', { name: 'Edit individual vertices' }).click();
    await p.getByRole('button', { name: 'Insert vertex' }).click();
    const middleY = p.getByRole('spinbutton', { name: /^Vertex 2 Y/ });
    await middleY.fill('30 mm');
    await middleY.press('Enter');

    await until(
      async () =>
        (await ink.getAttribute('points')).split(' ')[1]?.split(',')[1] === '30' &&
        (await ink.getAttribute('points')).split(' ').length === 3,
      3000,
    ).catch(async (error) => {
      throw new Error(
        error.message +
          ' ' +
          (await ink.getAttribute('points')) +
          ' ' +
          (await p.locator('.status-message').innerText()),
      );
    });
    assert.equal((await ink.getAttribute('points')).split(' ')[1].split(',')[1], '30');
    // The preview draws the edited path before the committed vertex table is rebound.
    await ready(p);
    const beforeDrag = await ink.getAttribute('points');
    const middleGrip = svg.locator('[data-artwork-vertex="1"]');
    await p.getByRole('spinbutton', { name: /^Vertex 3 Y/ }).focus();
    assert.equal(await svg.locator('[data-artwork-vertex="2"].inspected-vertex').count(), 1);
    await middleGrip.click();
    assert.equal(await p.locator('.vertex-table .active-vertex th').innerText(), '2');
    const centre = await middleGrip.boundingBox();
    const movedTo = await screen(svg, 10, 35);
    await p.mouse.move(centre.x + centre.width / 2, centre.y + centre.height / 2);
    await p.mouse.down();
    await p.mouse.move(movedTo.x, movedTo.y, { steps: 4 });
    await p.mouse.up();
    const expectedVertices = beforeDrag.split(' ');
    expectedVertices[1] = '10,35';
    await until(async () => (await ink.getAttribute('points')) === expectedVertices.join(' '));
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await ink.getAttribute('points'), beforeDrag);
    await p.getByRole('checkbox', { name: 'Closed path' }).check();
    const closed = beforeDrag + ' ' + beforeDrag.split(' ')[0];
    await until(async () => (await ink.getAttribute('points')) === closed);
    assert.equal(await svg.locator('[data-artwork-vertex]').count(), 3);
    const firstGrip = await svg.locator('[data-artwork-vertex="0"]').boundingBox();
    const nextStart = await screen(svg, 0, 20);
    await p.mouse.move(firstGrip.x + firstGrip.width / 2, firstGrip.y + firstGrip.height / 2);
    await p.mouse.down();
    await p.mouse.move(nextStart.x, nextStart.y, { steps: 4 });
    await p.mouse.up();
    const closedVertices = closed.split(' ');
    closedVertices[0] = closedVertices[3] = '0,20';
    await until(async () => (await ink.getAttribute('points')) === closedVertices.join(' '));
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await ink.getAttribute('points'), closed);
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Undo', 'Undo complete');
    await button(p, 'Draw rectangle').click();
    await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'rectangle');
    await p.mouse.click(a.x, a.y);
    await p.keyboard.press('Escape');
    await ready(p);
    assert.equal(commits, 2);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('regular polygons use the chosen side count and exact centre-to-vertex dimensions', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const svg = p.locator('svg.drawing');
      await button(p, 'Draw polygon').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'polygon');
      await p.getByRole('combobox', { name: 'Polygon sides' }).selectOption('4');
      const start = await screen(svg, 20, 20);
      await p.mouse.click(start.x, start.y);
      await p.keyboard.press('Tab');
      const form = p.getByRole('group', { name: 'Polygon dimensions' });
      await form.getByRole('textbox', { name: /Radius/ }).fill('5 mm');
      const angle = form.getByRole('textbox', { name: /Angle/ });
      await angle.fill('90');
      await angle.press('Enter');
      const ink = svg.locator('polyline.ink[points="20,15 25,20 20,25 15,20 20,15"]');
      await ink.waitFor();
      await p.locator('.shape-parameter select').waitFor();
      await p.keyboard.press('Escape');
      await pressAction(p, 'Undo', 'Undo complete');
      await ink.waitFor({ state: 'detached' });
      await pressAction(p, 'Redo', 'Redo complete');
      await ink.waitFor();
    } finally {
      await p.close();
    }
  });
  test('dimensioned schematic shapes use the accepted start, exact sizes and one undo step', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const svg = p.locator('svg.drawing');
      for (const kind of ['line', 'rectangle']) {
        await button(p, 'Draw ' + kind).click();
        await until(async () => (await svg.getAttribute('data-primitive-tool')) === kind);
        const start = await screen(svg, 20, 20);
        await p.mouse.click(start.x, start.y);
        if (kind === 'line') await p.keyboard.press('Tab');
        const entry = p.getByRole('group', {
          name: kind === 'rectangle' ? 'Rectangle dimensions' : 'Line dimensions',
        });
        const first = entry.getByRole('textbox').first();
        const second = entry.getByRole('textbox').last();
        if (kind === 'rectangle') {
          await p.keyboard.type('-9.125 mm');
          await p.keyboard.press('Tab');
          await p.keyboard.type('4.375 mm');
          assert.equal(await first.inputValue(), '-9.125 mm');
          assert.equal(await second.inputValue(), '4.375 mm');
        } else {
          await first.fill('0 mm');
          await second.fill('90');
        }
        if (kind === 'line') {
          await second.press('Enter');
          assert.equal(await first.getAttribute('aria-invalid'), 'true');
          await first.fill('12.345 mm');
        }
        await second.press('Enter');
        await entry.waitFor({ state: 'detached' });
        await p.locator('svg[data-primitive-tool]').waitFor();
        await p.keyboard.press('Escape');
        await until(async () => !(await svg.getAttribute('data-primitive-tool')));
        const points = await svg.locator('[data-object^="polyline:"] .ink').getAttribute('points');
        assert.equal(
          points,
          kind === 'line' ? '20,20 20,7.655' : '10.875,20 20,20 20,24.375 10.875,24.375 10.875,20',
        );
        await pressAction(p, 'Undo', 'Undo complete');
        assert.equal(await svg.locator('[data-object^="polyline:"] .ink').count(), 0);
      }
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('sheet circles and ellipses accept exact dimensions and survive save, undo and reload', async () => {
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const svg = p.locator('svg.drawing');
      const curves = svg.locator('[data-object^="polyline:"] ellipse.ink');
      await button(p, 'Draw ellipse').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'ellipse');
      const origin = await screen(svg, 20, 20);
      await p.mouse.click(origin.x, origin.y);
      await p.getByRole('group', { name: 'Ellipse dimensions' }).waitFor();
      await p.keyboard.press('Escape');
      await until(async () => !(await svg.getAttribute('data-primitive-tool')));
      assert.equal(await curves.count(), 0);
      for (const kind of ['circle', 'ellipse']) {
        await button(p, 'Draw ' + kind).click();
        await until(async () => (await svg.getAttribute('data-primitive-tool')) === kind);
        const start = await screen(svg, 20, 20);
        await p.mouse.click(start.x, start.y);
        await p.keyboard.press('Tab');
        const fields = (
          kind === 'circle'
            ? p.getByRole('group', { name: 'Circle dimensions' })
            : p.getByRole('group', { name: 'Ellipse dimensions' })
        ).getByRole('textbox');
        if (kind === 'circle') await fields.last().fill('6.5 mm');
        else await fields.first().fill('-8 mm');
        if (kind === 'ellipse') await fields.last().fill('3 mm');
        await fields.last().press('Enter');
        const curve = curves.locator(
          kind === 'circle' ? 'xpath=self::*[@rx="3.25"]' : 'xpath=self::*[@rx="4"]',
        );
        await curve.waitFor();
        await fields.first().waitFor({ state: 'detached' });
        await p.locator('svg[data-primitive-tool]').waitFor();
        await p.keyboard.press('Escape');
        await until(async () => !(await svg.getAttribute('data-primitive-tool')));

        assert.deepEqual(
          await curve.evaluate((n) => ['cx', 'cy', 'ry'].map((k) => n.getAttribute(k))),
          kind === 'circle' ? ['20', '20', '3.25'] : ['16', '21.5', '1.5'],
        );
      }
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await curves.count(), 1);
      await pressAction(p, 'Redo', 'Redo complete');
      await pressAction(p, 'Save project', 'Project saved');
      assert.equal(JSON.parse(await readFile(project(), 'utf8')).schema_version, 33);
      await p.reload();
      await until(async () => (await curves.count()) === 2);
      const rim = await screen(svg, 23.25, 20);
      await p.mouse.click(rim.x, rim.y);
      const radius = p.getByRole('spinbutton', { name: /Circle radius/ });
      await radius.fill('5 mm');
      await radius.press('Enter');
      const resized = svg.locator('ellipse.ink[rx="5"][ry="5"]');
      await resized.waitFor();
      assert.deepEqual(
        await resized.evaluate((n) => [n.getAttribute('cx'), n.getAttribute('cy')]),
        ['20', '20'],
      );
      await button(p, 'Draw line').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'line');
      const nearCentre = await screen(svg, 20.15, 20.1);
      await p.mouse.click(nearCentre.x, nearCentre.y);
      const nearRim = await screen(svg, 25.15, 20.1);
      await p.mouse.move(nearRim.x, nearRim.y);
      await p.locator('.status-message').filter({ hasText: 'Quadrant snap' }).waitFor();
      await p.mouse.click(nearRim.x, nearRim.y);
      await p.locator('.live-dimensions').waitFor({ state: 'detached' });
      await p.locator('svg[data-primitive-tool]').waitFor();
      await p.keyboard.press('Escape');
      await until(async () => !(await svg.getAttribute('data-primitive-tool')));
      await svg.locator('polyline.ink[points="20,20 25,20"]').waitFor({ state: 'attached' });
      await button(p, 'Draw circle').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'circle');
      await p.mouse.click(nearRim.x, nearRim.y);
      await p.keyboard.press('Tab');
      const nextRadius = p
        .getByRole('group', { name: 'Circle dimensions' })
        .getByRole('textbox', { name: /Radius/ });
      await nextRadius.fill('5 mm');
      await nextRadius.press('Enter');
      await svg.locator('ellipse.ink[cx="25"][cy="20"][rx="5"]').waitFor();
      await p.locator('.live-dimensions').waitFor({ state: 'detached' });
      await p.locator('svg[data-primitive-tool]').waitFor();
      await p.keyboard.press('Escape');
      await button(p, 'Draw line').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'line');
      await p.mouse.click(nearCentre.x, nearCentre.y);
      const intersection = await screen(svg, 22.55, 24.36);
      await p.mouse.move(intersection.x, intersection.y);
      await p.locator('.status-message').filter({ hasText: 'Intersection snap' }).waitFor();
      await p.mouse.click(intersection.x, intersection.y);
      await svg.locator('polyline.ink[points="20,20 22.5,24.33"]').waitFor({ state: 'attached' });

      await p.locator('.live-dimensions').waitFor({ state: 'detached' });
      await p.locator('svg[data-primitive-tool]').waitFor();
      await p.keyboard.press('Escape');

      // Construct a tangent to the first circle from the right quadrant of the second.
      await button(p, 'Draw line').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'line');
      const external = await screen(svg, 30, 20);
      await p.mouse.click(external.x, external.y);
      await p.getByRole('combobox', { name: 'Line endpoint snap' }).selectOption('tangent');
      await p.mouse.move(intersection.x, intersection.y);
      await p.locator('.status-message').filter({ hasText: 'Tangent snap' }).waitFor();
      await p.mouse.click(intersection.x, intersection.y);
      await svg.locator('polyline.ink[points="30,20 22.5,24.33"]').waitFor({ state: 'attached' });
      await p.locator('.live-dimensions').waitFor({ state: 'detached' });
      await p.locator('svg[data-primitive-tool]').waitFor();
      await p.keyboard.press('Escape');
      await button(p, 'Draw line').click();
      await until(async () => (await svg.getAttribute('data-primitive-tool')) === 'line');
      await p.mouse.click(nearCentre.x, nearCentre.y);
      await p.getByRole('combobox', { name: 'Line endpoint snap' }).selectOption('ortho');
      const offAxis = await screen(svg, 35, 23);
      await p.mouse.move(offAxis.x, offAxis.y);
      await p.locator('.status-message').filter({ hasText: 'Ortho' }).waitFor();
      const guide = svg.locator('.draft-alignment-guide[data-alignment="horizontal"]');
      await guide.waitFor({ state: 'attached' });
      assert.equal(await guide.getAttribute('y1'), '20');
      assert.equal(await guide.getAttribute('y2'), '20');
      await p.mouse.click(offAxis.x, offAxis.y);
      await p.locator('.live-dimensions').waitFor({ state: 'detached' });
      await p.locator('svg[data-primitive-tool]').waitFor();
      await p.keyboard.press('Escape');
      await guide.waitFor({ state: 'detached' });
      await until(async () => !(await svg.getAttribute('data-primitive-tool')));
      assert.ok(
        (
          await svg
            .locator('polyline.ink')
            .evaluateAll((nodes) => nodes.map((n) => n.getAttribute('points')))
        ).some((points) => /^20,20 3[45](?:\.\d+)?,20$/.test(points)),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
