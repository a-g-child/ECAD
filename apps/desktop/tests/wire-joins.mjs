/** Real electrical joins through hover targeting, ordinary clicks and the shared wire toolbar. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export function registerWireJoins({
  setup,
  begin,
  click,
  world,
  snapshot,
  until,
  routes,
  undo,
  redo,
  project,
  replaceProject,
}) {
  const count = (s, kind) => s.objects.filter((r) => r.target.kind === kind).length;
  async function create(p, from, to) {
    const before = await snapshot(p);
    await begin(p);
    await exposeDrawingPoints(p, [from, to]);
    await p.keyboard.down('Alt');
    await click(p, ...from);
    await click(p, ...to);
    await p.keyboard.press('Enter');
    await p.keyboard.up('Alt');
    await until(async () => routes(await snapshot(p)).length === routes(before).length + 1);
    await until(
      async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
    );
    return routes(await snapshot(p)).find(
      (r) => !routes(before).some((old) => old.target.id === r.target.id),
    );
  }
  async function prepare(p) {
    const target = await create(p, [110, 60], [150, 60]);
    const source = await create(p, [90, 80], [100, 80]);
    return { target, source, before: await snapshot(p) };
  }
  async function continueWire(p, source) {
    await exposeDrawingPoints(p, [
      [100, 80],
      [105, 80],
      [130, 60],
    ]);
    const grip = p.locator(
      `.route-free-ends [data-object="route:${source.target.id}"] [data-route-end="B"]`,
    );
    const box = await grip.boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await p.mouse.down();
    const to = await world(p, 105, 80);
    await p.mouse.move(to.x, to.y, { steps: 4 });
    await p.mouse.up();
    await p.locator('svg[data-wire-tool="continue"]').waitFor();
    await until(async () => await p.getByRole('button', { name: 'Back', exact: true }).isEnabled());
  }
  async function hover(p, kind, point, colour) {
    await exposeDrawingPoints(p, [point]);
    const q = await world(p, ...point);
    await p.mouse.move(q.x, q.y);
    const marker = p.locator(`.wire-connector-target[data-connection-kind="${kind}"]`);
    await marker.waitFor();
    const hint = p.locator('.wire-target-hint');
    await hint.waitFor();
    assert.match(
      await hint.innerText(),
      {
        section: /^Click to create T junction/,
        free_end: /^Click to join floating end/,
        terminal: /^Connect to .+/,
      }[kind],
    );
    assert.equal(await hint.evaluate((node) => getComputedStyle(node).pointerEvents), 'none');
    assert.equal(await marker.evaluate((n) => getComputedStyle(n).stroke), colour);
    assert.equal(
      await marker.evaluate((n) => getComputedStyle(n).animationName),
      'wire-connector-pulse',
    );
    return q;
  }
  test('a blocked cable branch suggests other connection points at the pointer and after clicking', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      const before = await snapshot(p);
      await begin(p);
      await exposeDrawingPoints(p, [
        [35, 30],
        [35, 15],
      ]);
      await click(p, 35, 30);
      const target = await world(p, 35, 15);
      await p.mouse.move(target.x, target.y);
      const marker = p.locator(
        '.wire-connector-target.connection-blocked[data-connection-kind="section"]',
      );
      await marker.waitFor();
      const message =
        'Can’t join to the middle of this cable. Choose a free end, device pin or junction.';
      assert.equal(await p.locator('.wire-target-hint').innerText(), message);
      await p.mouse.click(target.x, target.y);
      await until(async () =>
        p
          .locator('.status-message.error')
          .evaluateAll((nodes, text) => nodes.some((node) => node.textContent === text), message),
      );
      assert.equal(await p.getByRole('button', { name: 'Finish', exact: true }).isDisabled(), true);
      const after = await snapshot(p);
      assert.deepEqual(after.revision, before.revision);
      assert.deepEqual(after.scene, before.scene);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('floating-end targeting pulses cyan and merges into one continuous wire without a junction', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.emulateMedia({ reducedMotion: 'no-preference' });
      const { source, target, before } = await prepare(p);
      await continueWire(p, source);
      await exposeDrawingPoints(p, [
        [85, 45],
        [110.4, 60],
      ]);
      const q = await hover(p, 'free_end', [110.4, 60], 'rgb(0, 143, 199)');
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      assert.equal(await p.getByRole('button', { name: 'Finish', exact: true }).isDisabled(), true);
      await p.emulateMedia({ reducedMotion: 'reduce' });
      assert.equal(
        await p
          .locator('.wire-connector-target')
          .evaluate((n) => getComputedStyle(n).animationName),
        'none',
      );
      let delayed = false;
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request?.type === 'wire' && request.request.operation === 'preview' && !delayed) {
          delayed = true;
          await new Promise((resolve) => setTimeout(resolve, 250));
        }
        await route.continue();
      });
      await p.mouse.click(q.x, q.y);
      const otherPin = await world(p, 85, 45);
      await p.mouse.move(otherPin.x, otherPin.y);

      assert.equal(delayed, true);
      await p.unroute('**/bridge');
      assert.equal(await p.getByRole('dialog', { name: 'Wire drawing', exact: true }).count(), 0);
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      const after = await snapshot(p);
      assert.equal(count(after, 'conductor'), count(before, 'conductor') - 1);
      assert.equal(count(after, 'device'), count(before, 'device'));
      assert.equal(await p.locator('.junction-dot').count(), 0);
      assert.equal(
        routes(after).some((r) => r.target.id === target.target.id),
        false,
      );
      const kept = routes(after).find((r) => r.target.id === source.target.id);
      assert.deepEqual(kept.points[0], [90, 80]);
      assert.deepEqual(kept.points.at(-1), [150, 60]);
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      await redo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(after.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('section targeting pulses violet, cancels without edits and creates one reusable real junction dot', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.emulateMedia({ reducedMotion: 'no-preference' });
      const { source, target, before } = await prepare(p);
      const accept = async () => {
        await continueWire(p, source);
        const q = await hover(p, 'section', [130, 60.3], 'rgb(176, 60, 250)');
        assert.deepEqual((await snapshot(p)).revision, before.revision);
        return q;
      };
      await accept();
      await p.keyboard.press('Escape');
      await p.locator('.wire-target-hint').waitFor({ state: 'hidden' });
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      assert.equal(await p.locator('.junction-dot').count(), 0);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      const qJoin = await accept();
      await p.mouse.click(qJoin.x, qJoin.y);
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      const branched = await snapshot(p);
      assert.equal(count(branched, 'device'), count(before, 'device') + 1);
      assert.equal(count(branched, 'conductor'), count(before, 'conductor') + 1);
      assert.equal(await p.locator('.junction-dot').count(), 1);
      const junction = branched.scene.find((r) => r.shape === 'junction');
      assert.deepEqual(junction.points, [[130, 60]]);
      assert.deepEqual(
        routes(branched)
          .find((r) => r.target.id === target.target.id)
          .points.at(-1),
        [130, 60],
      );
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      const checkJunctionHint = async (ends) => {
        await exposeDrawingPoints(p, [junction.points[0]]);
        const dot = p.locator(`.junction-dot[aria-label$=" · ${ends} connected wire ends"]`);
        const hint = p.locator('.wire-selection-hint');
        const expected = `Junction · ${junction.label} · ${ends} connected wire ends`;
        // Loading the restored scene can clear the hover after the dot is rendered.
        await until(async () => {
          if (!(await dot.isVisible())) return false;
          await p.mouse.move(0, 0);
          await dot.hover({ timeout: 1000 });
          return (await hint.isVisible()) && (await hint.innerText()) === expected;
        });
      };
      await checkJunctionHint(3);
      await p.locator('.junction-dot').click();
      await p.mouse.move(0, 0);
      const selected = p.getByLabel('Editor selection', { exact: true });
      await selected
        .filter({ hasText: `Junction · ${junction.label} · 3 connected wire ends` })
        .waitFor();
      assert.equal(await p.locator('.junction-branch > .ink').count(), 3);
      assert.equal(await p.locator('.junction-branch.selected').count(), 0);
      assert.deepEqual((await snapshot(p)).revision, branched.revision);
      await click(p, 120, 90);
      await selected.filter({ hasText: 'No selection' }).waitFor();
      assert.equal(await p.locator('.junction-branch').count(), 0);
      await begin(p);
      await exposeDrawingPoints(p, [
        [120, 90],
        [130, 60],
      ]);
      await click(p, 120, 90);
      const q = await hover(p, 'terminal', [130, 60], 'rgb(32, 167, 101)');
      await p.mouse.click(q.x, q.y);
      await until(
        async () => count(await snapshot(p), 'conductor') === count(branched, 'conductor') + 1,
      );
      assert.equal(await p.locator('.junction-dot').count(), 1);
      assert.equal(count(await snapshot(p), 'device'), count(branched, 'device'));
      await checkJunctionHint(4);
      const connected = await snapshot(p);
      const branch = routes(connected).find(
        (r) => !routes(branched).some((previous) => previous.target.id === r.target.id),
      );
      assert.ok(branch);
      const end = branch.points.at(-1);
      const bend = branch.points.at(-2);
      const middle = bend.map((value, axis) => (value + end[axis]) / 2);
      await exposeDrawingPoints(p, [middle, bend, end]);
      const at = await world(p, ...middle);
      const top = await p.evaluate(
        ({ x, y }) => document.elementFromPoint(x, y)?.closest('[data-object]')?.dataset.object,
        at,
      );
      const openPicker = async () => {
        await p.mouse.click(at.x, at.y, { button: 'right' });
        const menu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
        await menu.getByRole('button', { name: 'Select other…', exact: true }).click();
        const picker = p.getByRole('dialog', { name: 'Select other drawing object', exact: true });
        await picker.waitFor();
        return picker.locator('[data-candidate^="route:"]');
      };
      const chooseSpan = async (candidate) => {
        const key = await candidate.getAttribute('data-candidate');
        const ink = p.locator(`g[data-object="${key}"]:has(> .hit-path)`);
        await candidate.focus();
        await ink.and(p.locator('.linked-highlight')).waitFor();
        await candidate.click();
        await ink.and(p.locator('.selected')).waitFor();
        await p.mouse.move(at.x, at.y);
        await p
          .locator('.wire-selection-hint')
          .filter({ hasText: 'Select wire segment' })
          .waitFor();
        await click(p, ...middle);
        await p.locator('.route-section-selected').waitFor({ state: 'attached' });
        assert.equal(await ink.and(p.locator('.route-section-parent')).count(), 1);
      };
      const branchKey = `route:${branch.target.id}`;
      const choices = await openPicker();
      assert.ok((await choices.count()) > 1, 'The span is shared by multiple routes');
      assert.equal(new Set(await choices.allTextContents()).size, await choices.count());
      const branchChoice = p.locator(`[data-candidate="${branchKey}"]`);
      assert.match(await choices.and(branchChoice).innerText(), /Wire · Free end ↔ /);
      if (top === branchKey) {
        await chooseSpan(
          choices.and(p.locator(`[data-candidate]:not([data-candidate="${top}"])`)).first(),
        );
        await p.keyboard.press('Escape');
        await p.locator('.route-section-selected').waitFor({ state: 'detached' });
        await openPicker();
      }
      await chooseSpan(branchChoice);
      await selected.filter({ hasText: 'Cut exposes 1 free end' }).waitFor();
      assert.match(await selected.innerText(), /will have 3 connected wire ends/);
      assert.equal(
        await p.locator(`g.selected[data-object="route:${branch.target.id}"]`).count(),
        1,
        `Expected to select the new branch at ${JSON.stringify(branch.points)}`,
      );
      assert.equal(await p.locator('.route-cut-end').count(), 1);
      assert.deepEqual((await snapshot(p)).revision, connected.revision);

      await p.keyboard.press('Delete');
      await p.locator('.status-message').filter({ hasText: 'Wire section deleted' }).waitFor();
      await checkJunctionHint(3);
      const cut = await snapshot(p);
      const otherBranches = (state) =>
        routes(state)
          .filter((route) => route.target.id !== branch.target.id)
          .map(({ route_junctions, ...route }) => ({
            ...route,
            junctionTerminals: route_junctions?.map((end) => end?.terminal),
          }));
      const survivor = routes(cut).find((r) => r.target.id === branch.target.id);
      assert.deepEqual(survivor.points, branch.points.slice(0, -1));
      assert.equal(survivor.route_free_ends[1], true);
      assert.deepEqual(otherBranches(cut), otherBranches(connected));

      const leadPoint = [bend[0] + 10, bend[1] - 10];
      await exposeDrawingPoints(p, [bend, leadPoint, end]);
      const grip = p.locator(
        `.route-free-ends [data-object="route:${branch.target.id}"] [data-route-end="B"]`,
      );
      const box = await grip.boundingBox();
      await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await p.mouse.down();
      const lead = await world(p, ...leadPoint);
      await p.mouse.move(lead.x, lead.y, { steps: 4 });
      await p.mouse.up();
      await p.locator('svg[data-wire-tool="continue"]').waitFor();
      await until(
        async () => await p.getByRole('button', { name: 'Back', exact: true }).isEnabled(),
      );
      const reconnect = await hover(p, 'terminal', end, 'rgb(32, 167, 101)');
      await p.mouse.click(reconnect.x, reconnect.y);
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      await checkJunctionHint(4);

      await undo(p);
      await checkJunctionHint(3);
      assert.deepEqual((await snapshot(p)).scene, cut.scene);
      await undo(p);
      await checkJunctionHint(4);
      assert.deepEqual((await snapshot(p)).scene, connected.scene);

      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(branched.scene),
      );
      await checkJunctionHint(3);
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      await redo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(branched.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
