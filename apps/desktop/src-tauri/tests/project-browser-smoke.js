(async () => {
  const smoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (read, label) => {
    const end = Date.now() + 20000;
    while (Date.now() < end) {
      const value = await read();
      if (value) return value;
      await new Promise((resolve) => setTimeout(resolve, 60));
    }
    throw new Error('Timed out waiting for ' + label);
  };
  const browser = () => document.querySelector('.project-browser[open]');
  const filter = (value) => {
    const search = browser().querySelector('input[type=search]');
    search.value = value;
    search.dispatchEvent(new Event('input'));
  };
  const rows = () => [...browser().querySelectorAll('.project-browser-row')];
  try {
    await until(() => browser() && rows().length === 2, 'startup project list');
    filter('not a match');
    if (rows().length) throw new Error('Search retained unmatched projects');
    filter('broken');
    rows()[0].click();
    await until(
      () => browser()?.querySelector('[role=status]').textContent,
      'invalid file feedback',
    );
    filter('sAmPlE');
    if (rows().length !== 1) throw new Error('Expected one case-insensitive filename match');
    rows()[0].click();
    await until(
      async () =>
        !browser() && (await smoke('probe')).state.reply.snapshot.path?.endsWith('Sample.ecad'),
      'open project',
    );
    document.getElementById('ribbon-tab-projects').click();
    await until(
      () =>
        !document.querySelector('#ribbon-panel-projects [data-action="workspace.projects"]')
          .disabled,
      'ribbon action',
    );
    document.querySelector('#ribbon-panel-projects [data-action="workspace.projects"]').click();
    await until(() => browser() && rows().length === 2, 'reopened project explorer');
    if (!rows()[0].textContent.startsWith('Sample.ecad'))
      throw new Error('Recently opened project missing from first row');
    rows()[0].click();
    await until(() => !browser(), 'return to current project');
    await smoke('finish');
  } catch (error) {
    await smoke('fail', String(error));
  }
})();
