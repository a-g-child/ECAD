/** Exercise placement with real canvas coordinates and Rust state. */
import assert from 'node:assert/strict';
import { exposeDrawingPoints } from './drawing-pointer.mjs';

export async function placeTestLabel(page, point, name, connection) {
  await exposeDrawingPoints(page, [point]);
  await page.getByRole('tab', { name: 'Electrical', exact: true }).click();
  await page.getByRole('button', { name: 'Global labels', exact: true }).click();
  const placement = page.getByRole('dialog', { name: 'Place global label' });
  await placement.waitFor();
  const xy = await page.locator('svg.drawing').evaluate((svg, point) => {
    const p = new DOMPoint(...point).matrixTransform(svg.getScreenCTM());
    return [p.x, p.y];
  }, point);
  await page.mouse.click(...xy);
  if (connection) {
    const choice = placement.getByRole('combobox', { name: 'Connection' });
    assert.ok((await choice.locator('option').count()) > 1);
    await choice.selectOption({ index: connection === 'core' ? 1 : 0 });
  }
  const input = placement.getByRole('combobox', { name: 'Net name' });
  await input.fill(name);
  await input.press('Enter');
  await page.locator('svg.drawing [data-global-label]').filter({ hasText: name }).waitFor();
  await input.waitFor({ state: 'hidden' });
  await page.keyboard.press('Escape');
  await placement.waitFor({ state: 'hidden' });
}
