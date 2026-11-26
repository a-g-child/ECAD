/** Wait for automatic comparison evidence, without simulating a removed Preview button. */
export async function automaticForm(dialog) {
  await dialog
    .page()
    .waitForFunction(
      (node) => node.getAttribute('aria-busy') !== 'true',
      await dialog.elementHandle(),
    );
}
