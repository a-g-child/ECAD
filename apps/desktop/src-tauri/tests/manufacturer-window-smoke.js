(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (fn, label) => {
    const end = Date.now() + 45000;
    while (Date.now() < end) {
      if (await fn()) {
        await invoke('trace', label);
        return;
      }
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error(label + ': ' + document.body.innerText.slice(-600));
  };
  const named = (name) => document.querySelector(`[aria-label="${name}"]`);
  const fill = (name, value) => {
    const input = named(name);
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  try {
    await invoke(
      'trace',
      `page ${location.href} scripts ${[...document.scripts].map((s) => s.src).join(', ')}`,
    );
    if (location.pathname.endsWith('manufacturer-library.html')) {
      await until(
        () =>
          named('New manufacturer part')?.getClientRects().length &&
          !named('New manufacturer part').disabled,
        'manufacturer window ready',
      );
      const probe = await invoke('probe');
      if (!probe.library_on_screen) throw new Error('Manufacturer window bounds are off screen');
      if (probe.stage === 1) {
        await until(
          () => named('Order code')?.value === 'NATIVE-MFP',
          'published part retained after reopen',
        );
        if (document.querySelector('#app').inert)
          throw new Error('Detached catalogue content is inert');
        await invoke('reopened');
        await window.__TAURI_INTERNALS__.invoke('close_library_window');
        return;
      }
      named('New manufacturer part').click();
      await until(
        () => named('Manufacturer') && !named('Manufacturer').disabled,
        'manufacturer draft editable',
      );
      fill('Manufacturer', 'Native manufacturer');
      fill('Order code', 'NATIVE-MFP');
      await until(
        async () => (await invoke('probe')).manufacturer_pending,
        'manufacturer pending fields',
      );
      await until(async () => {
        const p = await invoke('probe');
        return p.manufacturer_opening === '2' && p.stage === 1;
      }, 'refocus existing manufacturer window');
      if (
        named('Manufacturer').value !== 'Native manufacturer' ||
        named('Manufacturer').disabled ||
        named('Order code').value !== 'NATIVE-MFP'
      )
        throw new Error('Refocusing replaced the pending manufacturer draft');
      await window.__TAURI_INTERNALS__.invoke('close_library_window');
      await until(
        () => document.body.innerText.includes('before closing the library'),
        'manufacturer close protection',
      );
      await invoke('attempt-exit');
      await until(
        () => document.body.innerText.includes('before quitting ŒCAD'),
        'native quit protection event',
      );
      await until(
        async () => (await invoke('probe')).manufacturer_pending,
        'quit retains unpublished fields',
      );
      await until(() => !named('Publish part revision').disabled, 'publication destination ready');
      named('Publish part revision').click();
      await until(() => !named('Add part to project').disabled, 'manufacturer revision published');
      named('Add part to project').click();
      await until(async () => {
        const p = await invoke('probe');
        return !p.manufacturer_pending && p.dirty;
      }, 'project import retained in shared controller');
      await invoke('library-tested');
      await window.__TAURI_INTERNALS__.invoke('close_library_window');
    } else {
      await until(
        () => named('Manufacturer parts library') && !named('Manufacturer parts library').disabled,
        'manufacturer ribbon ready',
      );
      named('Manufacturer parts library').click();
      await until(
        async () => (await invoke('probe')).windows.includes('manufacturer-library'),
        'manufacturer detached window opened',
      );
      if (
        document.querySelector('#app').inert ||
        !document.querySelector('svg.drawing').getBoundingClientRect().width
      )
        throw new Error('Main drawing is unavailable while manufacturer window is open');
      await until(
        async () => (await invoke('probe')).manufacturer_pending,
        'draft opened in detached window',
      );
      await until(
        async () => !!(await invoke('probe')).state.context,
        'captured refocus destination ready',
      );
      await window.__TAURI_INTERNALS__.invoke('open_manufacturer_library', {
        context: (await invoke('probe')).state.context,
        client: '1', // Fresh main page; no reconnect occurs in this native smoke.
      });
      await invoke('library-tested'); // Acknowledge completion of the native show/focus request.
      await until(async () => {
        const p = await invoke('probe');
        return p.stage === 1 && !p.windows.includes('manufacturer-library');
      }, 'manufacturer window closes after publication and import');
      await until(
        () =>
          document
            .querySelector('.status-message')
            ?.textContent.includes('Part revision added to project'),
        'main import handoff',
      );
      await until(
        () => !named('Manufacturer parts library').disabled,
        'manufacturer refocus ready',
      );
      named('Manufacturer parts library').click();
      await until(async () => {
        const p = await invoke('probe');
        return p.stage === 2 && !p.windows.includes('manufacturer-library');
      }, 'manufacturer catalogue reopens without losing publication');
      const undo = () => document.querySelector('.quick-access [data-action="document.undo"]');
      await until(() => undo() && !undo().disabled, 'main import undo available');
      undo().click();
      await until(
        async () => !(await invoke('probe')).dirty,
        'main undo restores clean checkpoint',
      );
      await invoke('finish');
    }
  } catch (error) {
    await invoke('fail', String(error));
  }
})();
