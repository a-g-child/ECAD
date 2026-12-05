/** Build the valid body needed by retained-session/catalogue regressions through real UI tools. */
export async function seedSymbol(p, until, snapshot) {
  await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
  await p.getByRole('button', { name: 'Draw symbol rectangle', exact: true }).click();
  await p.locator('#symbol-editor-panel[data-tool="rectangle"]').waitFor();
  const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
  for (const point of [
    [0, 0],
    [20, 10],
  ]) {
    const q = await svg.evaluate((s, [x, y]) => {
      const q = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
      return { x: q.x, y: q.y };
    }, point);
    await p.mouse.click(q.x, q.y);
  }
  await until(async () => (await snapshot()).symbol_editor.artwork.length === 1);
  await p.getByRole('button', { name: 'Path 1', exact: true }).waitFor();
  for (let n = 1; n <= 2; n++) {
    await p.getByRole('button', { name: 'Add symbol pin', exact: true }).click();
    await until(async () => (await snapshot()).symbol_editor.pins.length === n);
    // Rust can answer snapshot queries before the action reply unlocks the inspector.
    await until(
      async () =>
        await p
          .getByRole('textbox', { name: 'Symbol name', exact: true })
          .evaluate((e) => !e.closest('[inert]')),
    );
  }
}

/** Legacy editor-only fixture access stays in the palette, outside the library ribbon. */
export async function openSymbolEditor(p, { freeGeometry = true } = {}) {
  // These existing free-geometry fixtures deliberately test sub-grid coordinates.
  if (freeGeometry)
    await p.evaluate(async () => {
      const { drawingGrid, setDrawingGrid } = await import('/src/shared/drawing/grid.ts');
      const { symbolGridContext } = await import('/src/editors/symbol/symbol-geometry.ts');
      setDrawingGrid({ ...drawingGrid(symbolGridContext), snap: false }, symbolGridContext);
    });
  await p.locator('.header-search').click();
  await p.getByRole('textbox', { name: 'Search commands', exact: true }).fill('symbol.open');
  await p.locator('.palette-item').filter({ hasText: 'Edit symbol definition' }).click();
  await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
}

/** Select an exact definition in the library opened from the Drawing ribbon. */
export async function choosePlacementSymbol(
  page,
  revision,
  { direct = false, showMapping = !direct } = {},
) {
  const library = page.getByRole('dialog', { name: 'Symbol library', exact: true });
  await library.getByRole('button', { name: 'List view', exact: true }).click();
  const selector = revision
    ? `[data-result-key="project:${revision.split(':')[0]}"]`
    : '[data-result-key^="builtin:"]';
  const result = revision
    ? library.locator(selector).first()
    : library.locator(selector).filter({ hasText: 'Generic two-pin device' }).first();
  await result.click();
  await library
    .getByRole('button', { name: direct ? 'Place symbol' : 'Place with options…', exact: true })
    .click();
  await library.waitFor({ state: 'hidden' });
  if (showMapping) {
    const details = page.locator('dialog[open] .symbol-placement-details');
    await details.waitFor();
    if (!(await details.evaluate((node) => node.open))) await details.locator('summary').click();
  }
}
