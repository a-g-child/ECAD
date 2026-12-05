(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (fn, label) => {
    const end = Date.now() + (location.pathname.endsWith('cable-library.html') ? 15000 : 40000);
    while (Date.now() < end) {
      if (await fn()) {
        await invoke('trace', label);
        return;
      }
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error(
      label +
        ': ' +
        document.body.innerText.slice(-500) +
        ' / ' +
        document.activeElement?.outerHTML.slice(0, 180),
    );
  };
  const named = (label) => document.querySelector(`[aria-label="${label}"]`);
  try {
    if (location.pathname.endsWith('cable-library.html')) {
      await until(
        () => named('New cable type')?.getClientRects().length && !named('New cable type').disabled,
        'open cable catalogue',
      );
      document.documentElement.dataset.density = 'comfortable';
      for (const label of ['New cable type', 'Create cable from type…', 'Save cable to library']) {
        const control = named(label);
        await until(() => {
          const box = control.getBoundingClientRect();
          return (
            box.width > 0 &&
            box.height > 0 &&
            box.left >= 0 &&
            box.right <= innerWidth + 1 &&
            box.top >= 0 &&
            box.bottom <= innerHeight + 1 &&
            control.contains(
              document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2),
            )
          );
        }, label + ' visible at comfortable density');
      }
      named('New cable type').click();
      const name = named('Cable type name');
      await until(() => document.activeElement === name && !name.disabled, 'new cable fields');
      name.value = 'Bench harness';
      name.dispatchEvent(new Event('input', { bubbles: true }));
      await until(async () => (await invoke('probe')).cable_pending, 'pending fields');
      await window.__TAURI_INTERNALS__.invoke('close_library_window');
      await until(
        () => document.body.innerText.includes('before closing the library'),
        'close protection',
      );
      named('Save cable to library').click();
      await until(() => !named('Create cable from type…').disabled, 'saved cable type');
      named('Create cable from type…').click();
    } else {
      await until(
        () => named('Cable library') && !named('Cable library').disabled,
        'cable ribbon command',
      );
      named('Cable library').click();
      await until(
        async () => (await invoke('probe')).windows.includes('cable-library'),
        'second window',
      );
      if (
        document.querySelector('#app').inert ||
        !document.querySelector('svg.drawing').getBoundingClientRect().width
      )
        throw new Error('Schematic unavailable');
      await until(
        () =>
          document.querySelector('dialog[open] [aria-label="Cable designation"]')?.value ===
          'Bench harness',
        'project cable handoff',
      );
      const form = document.querySelector('dialog[open]');
      [...form.querySelectorAll('button')].find((b) => b.textContent === 'Cancel').click();
      await until(async () => !(await invoke('probe')).dirty, 'cancel project creation');
      await invoke('finish');
    }
  } catch (e) {
    await invoke('fail', String(e));
  }
})();
