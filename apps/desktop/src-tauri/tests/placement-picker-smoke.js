(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (read, label) => {
    const end = Date.now() + 20000;
    while (Date.now() < end) {
      const value = await read();
      if (value) return value;
      await new Promise((resolve) => setTimeout(resolve, 75));
    }
    throw new Error(
      'Timed out waiting for ' + label + ' ' + document.querySelector('[role=status]')?.textContent,
    );
  };
  const action = (host, name) =>
    [...host.querySelectorAll('button')].find((b) => b.textContent.trim() === name && !b.disabled);
  try {
    const library = await until(
      () => document.querySelector('button[aria-label="Symbol library"]:not(:disabled)'),
      'library',
    );
    const before = await invoke('probe');
    library.click();
    const panel = await until(
      () => document.querySelector('.symbol-bar:not([hidden])'),
      'symbol pointer placement',
    );
    if (document.querySelector('dialog[open] #symbol-placement-heading'))
      throw new Error('Unexpected placement review');
    const end = Date.now() + 10000;
    while ((await invoke('probe')).windows.includes('symbol-library')) {
      if (Date.now() >= end) throw new Error('Symbol library stayed open after placement');
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    (await until(() => action(panel, 'Cancel'), 'cancel placement')).click();
    await until(() => panel.hidden, 'cancelled preview');
    await until(async () => {
      const after = await invoke('probe');
      const revision = after.state.reply.snapshot.revision;
      const original = before.state.reply.snapshot.revision;
      if (revision.epoch !== original.epoch || revision.sequence !== original.sequence)
        throw new Error('Cancelled placement changed the project revision');
      return after.dirty === before.dirty;
    }, 'placement cancellation to release the native close guard');
    await invoke('finish');
  } catch (error) {
    await invoke('fail', String(error));
  }
})();
