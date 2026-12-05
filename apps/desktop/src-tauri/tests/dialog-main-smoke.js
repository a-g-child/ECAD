(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  let phase = 'initial readiness';
  const until = async (fn) => {
    const end = Date.now() + 30000;
    while (Date.now() < end) {
      if (await fn()) return;
      await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error(
      'Timed out in ' + phase + ': ' + document.querySelector('.status-message')?.textContent,
    );
  };
  let preferences;
  let open;
  const preferenceClick = async () => {
    const menu = [...document.querySelectorAll('.menubar .menu')].find(
      (m) => m.querySelector('summary').textContent === 'File',
    );
    const summary = menu.querySelector('summary');
    summary.focus();
    summary.click();
    const command = menu.querySelector('[data-action="workspace.appearance"]');
    // Exercise the native focus gap between pointer down and click explicitly.
    command.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
    summary.blur();
    await new Promise((r) => setTimeout(r, 60));
    if (!menu.open) throw new Error('Menu closed during an empty native focus transition');
    command.click();
    await until(() => preferences.open);
    [...preferences.querySelectorAll('button')].find((b) => b.textContent === 'Cancel').click();
    await until(() => !preferences.open && !open.disabled);
  };
  try {
    await until(() => {
      preferences = document.querySelector('dialog[aria-label="Preferences"]');
      open = document.querySelector('.quick-access [data-action="document.open"]');
      return preferences && open && !open.disabled;
    });
    phase = 'integrated application header';
    const header = open.closest('header');
    if (
      !header?.querySelector('[data-action="document.save"]') ||
      !header.querySelector('.header-search')
    )
      throw new Error('Missing project controls or command search in header');
    if (/Mac/.test(navigator.platform) && !header.hasAttribute('data-tauri-drag-region'))
      throw new Error('Missing macOS title bar drag region');
    header.querySelector('.header-search').click();
    const palette = document.querySelector('dialog[aria-label="Search commands"]');
    await until(() => palette?.open);
    palette.close();
    for (const [index, mode] of [
      'picker-cancel',
      'picker-cancel',
      'picker-cancel',
      'picker-error',
      'picker-open',
      'picker-cancel',
    ].entries()) {
      phase = mode + ' ' + index;
      await invoke(mode);
      open.click();
      await until(async () => (await invoke('probe')).picker_calls === index + 1 && !open.disabled);
      if (
        mode === 'picker-error' &&
        !document.querySelector('.status-message').textContent.includes('chooser failure')
      )
        throw new Error('Chooser failure was not reported');
      phase = 'preferences after ' + mode + ' ' + index;
      await preferenceClick();
    }
    const probe = await invoke('probe');
    if (probe.dirty || probe.pending) throw new Error('Lifecycle attempts changed the project');
    await invoke('finish');
  } catch (error) {
    const probe = await invoke('probe');
    await invoke(
      'fail',
      String(error) +
        JSON.stringify({
          native: window.isTauri,
          url: location.href,
          open: open?.outerHTML,
          dialogs: [...document.querySelectorAll('dialog[open]')].map((d) =>
            d.getAttribute('aria-label'),
          ),
          probe: {
            dirty: probe.dirty,
            pending: probe.pending,
            picker_calls: probe.picker_calls,
            windows: probe.windows,
          },
        }),
    );
  }
})();
