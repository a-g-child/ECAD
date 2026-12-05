(async () => {
  const ipc = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (fn, label) => {
    const end = Date.now() + 45000;
    while (Date.now() < end) {
      if (await fn()) {
        void ipc('trace', label);
        return;
      }
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error(label + ': ' + document.body.innerText.slice(-700));
  };
  const named = (name) => document.querySelector(`[aria-label="${name}"]`);
  const button = (text) =>
    [...document.querySelectorAll('button')].find((b) => b.textContent === text);
  const fill = (name, value) => {
    const input = named(name);
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  try {
    await ipc('trace', `${location.href} ${[...document.scripts].map((s) => s.src).join(', ')}`);
    if (location.pathname.endsWith('symbol-part-mapping.html')) {
      await until(
        () => named('Mapping symbol')?.options.length > 1 && !named('Mapping symbol').disabled,
        'native mapper sources',
      );
      const symbol = named('Mapping symbol');
      symbol.value = [...symbol.options].find((o) =>
        o.textContent.startsWith('Generic two-pin device'),
      ).value;
      symbol.dispatchEvent(new Event('change', { bubbles: true }));
      await until(() => named('Mapping mode')?.value === 'automatic', 'automatic mapping ready');
      named('Mapping mode').value = 'custom';
      named('Mapping mode').dispatchEvent(new Event('change', { bubbles: true }));
      await until(async () => (await ipc('probe')).mapping_pending, 'native mapper pending guard');
      named('Close symbol manufacturer mapping').click();
      await until(
        () =>
          document
            .querySelector('[role="alert"]')
            ?.textContent.includes('Apply or cancel the mapping before closing'),
        'native mapper close protected',
      );
      await until(() => !button('Apply part mapping').disabled, 'native mapping save available');
      button('Apply part mapping').click();
      await until(
        () => document.body.textContent.includes('Mapping saved'),
        'native mapping saved',
      );
      if (button('Apply part mapping').getBoundingClientRect().bottom > innerHeight)
        throw new Error('Native mapping actions are outside the window');
      if ((await ipc('probe')).mapping_pending)
        throw new Error('Mapping pending marker remained after saving');
      await ipc('library-tested');
      await window.__TAURI_INTERNALS__.invoke('close_library_window');
    } else if (location.pathname.endsWith('manufacturer-library.html')) {
      await until(
        () =>
          named('New manufacturer part')?.getClientRects().length &&
          !named('New manufacturer part').disabled,
        'native source library ready',
      );
      named('New manufacturer part').click();
      await until(
        () => named('Manufacturer') && !named('Manufacturer').disabled,
        'native mapping source editable',
      );
      fill('Manufacturer', 'Native mapping maker');
      fill('Order code', 'MAPPING-3');
      fill('Number of connections', '3');
      named('Publish part revision').click();
      await until(
        () => named('Assign to symbol') && !named('Assign to symbol').disabled,
        'native mapping source published',
      );
      await until(() => named('Native mapping maker MAPPING-3'), 'native published result visible');
      named('Native mapping maker MAPPING-3').click();
      named('Assign to symbol').click();
      await until(async () => {
        const error = [...document.querySelectorAll('[role="alert"]')]
          .map((e) => e.textContent)
          .filter(Boolean)
          .join(' · ');
        if (error) throw new Error('Native mapper launch: ' + error);
        return (await ipc('probe')).windows.includes('symbol-part-mapping');
      }, 'native source handoff');
    } else {
      await until(
        () => named('Manufacturer parts library') && !named('Manufacturer parts library').disabled,
        'native mapping ribbon ready',
      );
      named('Manufacturer parts library').click();
      await until(
        async () => (await ipc('probe')).windows.includes('symbol-part-mapping'),
        'native separate mapping window opened',
      );
      if (
        document.querySelector('#app').inert ||
        !document.querySelector('svg.drawing').getBoundingClientRect().width
      )
        throw new Error('Main drawing was blocked by mapper');
      await until(async () => {
        const probe = await ipc('probe');
        return probe.stage === 1 && !probe.windows.includes('symbol-part-mapping');
      }, 'native mapper save and close');
      await ipc('finish');
    }
  } catch (error) {
    await ipc('trace', 'Mapping smoke failure: ' + String(error));
    await ipc('fail', String(error));
  }
})();
