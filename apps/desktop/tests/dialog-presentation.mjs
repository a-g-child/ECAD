/** Check user-visible bounds and fixed actions without changing the captured review. */
import assert from 'node:assert/strict';

export async function assertDialogPresentation(p, dialog, primary, scroll = '.review-dialog-body') {
  const viewport = p.viewportSize();
  const bounds = await dialog.boundingBox();
  assert.ok(
    bounds.x >= 0 &&
      bounds.y >= 0 &&
      bounds.x + bounds.width <= viewport.width &&
      bounds.y + bounds.height <= viewport.height,
  );
  const header = dialog.locator('.settings-header');
  const footer = dialog.locator('.settings-footer');
  assert.equal(await header.locator('h2').count(), 1);
  assert.equal(await footer.locator('button').last().innerText(), primary);
  const top = await header.boundingBox();
  const bottom = await footer.boundingBox();
  await dialog.locator(scroll).evaluate((n) => {
    n.scrollTop = n.scrollHeight;
  });
  assert.deepEqual(await header.boundingBox(), top);
  assert.deepEqual(await footer.boundingBox(), bottom);
  assert.equal(await dialog.evaluate((n) => n.scrollWidth > n.clientWidth), false);
  const feedback = dialog.locator('.settings-error').first();
  if (await feedback.isVisible()) {
    const error = await feedback.boundingBox();
    assert.ok(error.y >= top.y + top.height && error.y + error.height <= bottom.y);
  }
}
