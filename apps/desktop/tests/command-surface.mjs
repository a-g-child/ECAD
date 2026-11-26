/** Follow the visible command surfaces, including shared history and secondary command dialogs. */
const history = new Set(['Undo', 'Redo', 'Save project', 'Save template revision']);
const secondary = new Set([
  'Review symbol revision',
  'New template',
  'Open saved template',
  'Template text and graphics',
  'Revert property fields',
  'Reload template library',
  'Add saved revision to project',
  'Close template editor',
  'Discard template draft',
  'Drawing defaults and styles',
  'Sheets and paper',
  'Connection reports',
  'Align drawing origins',
  'Distribute drawing origins',
]);
/** Invoke the real shared menu by stable action ID, including commands moved out of ribbons. */
export async function menuCommand(p, label, id) {
  const menu = p.locator('.menubar .menu').filter({
    has: p.locator('summary', { hasText: new RegExp(`^${label}$`) }),
  });
  if (!(await menu.evaluate((node) => node.open))) await menu.locator('summary').click();
  await menu.locator(`[data-action="${id}"]`).click();
}
export function commandControl(p, name, scope) {
  if (history.has(name))
    return p.locator('.quick-access').getByRole('button', { name, exact: true });
  if (secondary.has(name))
    return p
      .locator(
        ['Align drawing origins', 'Distribute drawing origins'].includes(name)
          ? 'dialog.ribbon-group-menu'
          : 'dialog.command-menu:not(.ribbon-group-menu)',
      )
      .getByRole('button', { name, exact: true, includeHidden: true });
  return (scope ?? p).getByRole('button', { name, exact: true });
}
export async function clickCommand(p, name, scope) {
  if (history.has(name)) return commandControl(p, name).click();
  const direct = (scope ?? p).getByRole('button', { name, exact: true });
  for (const candidate of await direct.all())
    if (await candidate.isVisible()) return candidate.click();
  const panel = scope ?? p.locator('.ribbon-panel:not([hidden])');
  if (['Align drawing origins', 'Distribute drawing origins'].includes(name))
    await panel.getByRole('button', { name: 'Arrange commands', exact: true }).click();
  else await panel.locator('.ribbon-management').click();
  await p.locator('dialog.command-menu[open]').getByRole('button', { name, exact: true }).click();
}
