(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (f) => {
    const end = Date.now() + 45000;
    while (Date.now() < end) {
      if (await f()) return;
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error('Native Place destination did not become available');
  };
  try {
    const place = () =>
      [...document.querySelectorAll('button')].find((b) => b.textContent === 'Place symbol');
    await until(() => !!document.querySelector('[data-result-key]'));
    document.querySelector('[data-result-key]').click();
    await until(() => !place().disabled);
    place().click();
  } catch (e) {
    await invoke('fail', String(e));
  }
})();
