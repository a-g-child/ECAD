(async () => {
  const smoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const wait = async (condition) => {
    const deadline = Date.now() + 30000;
    while (Date.now() < deadline) {
      if (await condition()) return;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    throw new Error('Timed out waiting for ' + condition);
  };
  const dialog = () => document.querySelector('dialog[open][aria-label="Close ŒCAD"]');
  const click = (parent, text) =>
    [...parent.querySelectorAll('button')].find((b) => b.textContent === text).click();
  try {
    await wait(() => document.querySelector('.status-message')?.textContent.startsWith('Ready'));
    const file = [...document.querySelectorAll('.menubar .menu')].find(
      (menu) => menu.querySelector('summary').textContent === 'File',
    );
    file.querySelector('summary').click();
    file.querySelector('[data-action="document.metadata.edit"]').click();
    const findProperties = () => document.querySelector('dialog[open][aria-labelledby="project-information-heading"]');
    await wait(findProperties);
    const properties = findProperties();
    const title = properties.querySelector('[aria-label="Project title"]');
    title.value = 'Close regression';
    title.dispatchEvent(new Event('input', { bubbles: true }));
    click(properties, 'Apply properties');
    await wait(async () => !properties.open && (await smoke('probe')).dirty);
    await smoke('attempt-close');
    await wait(dialog);
    await smoke('attempt-close');
    click(dialog(), 'Cancel');
    await wait(() => !dialog());
    if (!(await smoke('probe')).dirty) throw new Error('Cancel discarded the project');
    await smoke('attempt-exit');
    await wait(dialog);
    const mode = await smoke('close-choice');
    await smoke('trace', 'confirming ' + mode);
    click(dialog(), mode === 'close-save' ? 'Save and close' : 'Discard and close');
  } catch (e) {
    await smoke('fail', String(e));
  }
})();
