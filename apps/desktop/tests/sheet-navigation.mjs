/** Exercise the same sheet pills and project page tree used in the workbench. */
export function activeSheetId(page) {
  return page
    .locator('.editor-tab.active[data-kind="sheet"]')
    .evaluateAll((tabs) => tabs[0]?.dataset.key.split(':').at(-1) ?? '');
}

export async function openProjectSheet(page, id) {
  const pill = page.locator(`[role="tab"][data-editor-key^="sheet:"][data-editor-key$=":${id}"]`);
  if (await pill.count()) return pill.click();
  const pages = page.getByRole('button', { name: 'Project pages', exact: true });
  const returnToElectrical = (await pages.getAttribute('aria-pressed')) !== 'true';
  if (returnToElectrical) await pages.click();
  await page.locator(`button[data-sheet="${id}"]`).click();
  if (returnToElectrical)
    await page.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
}

export function projectSheetIds(page) {
  return page.evaluate(async () => {
    const response = await fetch('/bridge', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ type: 'snapshot' }),
    });
    return (await response.json()).ok.snapshot.sheets.map((sheet) => sheet.id);
  });
}
