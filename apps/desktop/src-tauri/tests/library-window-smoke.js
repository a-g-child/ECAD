(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (f) => {
    const end = Date.now() + 45000;
    while (Date.now() < end) {
      if (await f()) return;
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error('Library smoke timed out');
  };
  const button = (text) =>
    [...document.querySelectorAll('button')].find(
      (b) => b.getAttribute('aria-label') === text || b.textContent === text,
    );
  try {
    await until(() => document.querySelector('[aria-label="Search symbol library"]'));
    // Window creation and restored bounds settle asynchronously in the native host.
    await until(async () => (await invoke('probe')).library_on_screen);
    const probe = await invoke('probe');
    if (!probe.library_on_screen)
      throw new Error('Restored library bounds are outside display work areas');
    const first = probe.stage === 0;
    if (!first) {
      await until(() =>
        [...document.querySelector('[aria-label="Edit category"]').options].some(
          (o) => o.textContent === 'Native category',
        ),
      );
      await invoke('reopened');
      return;
    }
    await until(() => !document.querySelector('[aria-label="Category name"]').disabled);
    const field = document.querySelector('[aria-label="Category name"]');
    field.value = 'Pending native category';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    await until(async () => (await invoke('probe')).pending);
    await window.__TAURI_INTERNALS__.invoke('close_library_window');
    await until(() =>
      document.body.textContent.includes(
        'Save or revert pending library fields before closing the library',
      ),
    );
    if (!(await invoke('probe')).windows.includes('symbol-library'))
      throw new Error('Pending fields allowed native close');
    button('Revert category fields').click();
    await until(async () => !(await invoke('probe')).pending);
    await until(() => !field.disabled);
    field.value = 'Native category';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    await until(async () => (await invoke('probe')).pending);
    button('Save category').click();
    await until(async () => !(await invoke('probe')).pending);
    await until(() =>
      [...document.querySelector('[aria-label="Edit category"]').options].some(
        (o) => o.textContent === 'Native category',
      ),
    );
    if ((await invoke('probe')).dirty) throw new Error('Catalogue publication dirtied the project');

    await until(() => [...document.querySelectorAll('[data-result-key]')].length > 0);
    const content = document.querySelector('.symbol-library-content').getBoundingClientRect();
    const firstResult = document.querySelector('[data-result-key]').getBoundingClientRect();
    const tree = document.querySelector('.symbol-library-tree').getBoundingClientRect();
    if (
      getComputedStyle(document.querySelector('#app')).display !== 'flex' ||
      content.height < 250 ||
      firstResult.height < 15 ||
      tree.height < 60 ||
      firstResult.top < content.top ||
      firstResult.bottom > content.bottom
    )
      throw new Error('Detached library contents are clipped or hidden by the workspace layout');
    const entry = document.querySelector('[data-result-key]');
    const x = Math.round(firstResult.left + firstResult.width / 2);
    const y = Math.round(firstResult.top + firstResult.height / 2);
    entry.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: x, clientY: y }));
    const menu = document.querySelector('dialog[open][aria-label="Symbol actions"]');
    if (!menu) throw new Error('Right-click did not open the symbol menu');
    const box = menu.getBoundingClientRect();
    const rowHeight = parseFloat(getComputedStyle(menu).getPropertyValue('--control-height'));
    if (
      box.height > menu.children.length * rowHeight + 12 ||
      Math.abs(box.left - Math.min(x, innerWidth - box.width)) > 1 ||
      Math.abs(box.top - Math.min(y, innerHeight - box.height)) > 1
    )
      throw new Error('Symbol menu did not fit its commands at the pointer');
    menu.close();
    button('Thumbnail view').click();
    await until(() => document.querySelector('svg[data-thumbnail-revision]'));
    button('List view').click();
    // The main-window phase edits pin 1 of this copy.
    button('Generic two-pin device').click();
    await until(() => !button('Duplicate').disabled);
    button('Duplicate').click();
    await until(async () => !!(await invoke('probe')).state.reply.snapshot.symbol_editor);
    await invoke('library-tested');
    await until(() => !button('New symbol').disabled);
    await window.__TAURI_INTERNALS__.invoke('close_library_window');
  } catch (e) {
    await invoke('fail', String(e));
  }
})();
