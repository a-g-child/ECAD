(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const named = (name) => document.querySelector(`[aria-label="${name}"]`);
  async function wait(check, label) {
    for (let i = 0; i < 300; i++) {
      if (await check()) {
        await invoke('trace', label);
        return;
      }
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error(label + ' / ' + document.body.innerText.slice(-700));
  }
  try {
    if (location.pathname.endsWith('template-library.html')) {
      await wait(
        () => named('Saved template preview')?.childElementCount && !named('New template').disabled,
        'select saved layout',
      );
      named('New template').click();
      await wait(
        () =>
          Array.from(document.querySelectorAll('[data-template-key]')).some((row) =>
            row.textContent.includes('Workshop sheet'),
          ),
        'saved revision in detached library',
      );
      await invoke('library-tested');
    } else {
      await wait(
        () => document.querySelector('.status-message')?.textContent.startsWith('Ready'),
        'workspace ready',
      );
      await wait(
        () =>
          document.querySelector('[role="tab"][aria-label="Library"]') ||
          [...document.querySelectorAll('[role="tab"]')].some((el) => el.textContent === 'Library'),
        'library tab',
      );
      [...document.querySelectorAll('[role="tab"]')]
        .find((el) => el.textContent === 'Library')
        .click();
      const browse = () => document.querySelector('button[data-action="library.templates"]');
      await wait(() => browse()?.getClientRects().length && !browse().disabled, 'open templates');
      browse().click();
      await wait(
        () => named('Template name')?.value === 'New drawing template',
        'new draft in editor',
      );
      const name = named('Template name');
      name.focus();
      name.value = 'Workshop sheet';
      name.dispatchEvent(new Event('input', { bubbles: true }));
      await wait(() => !named('Save template to library').disabled, 'save enabled');
      named('Save template to library').click();
      await wait(async () => (await invoke('probe')).stage === 1, 'detached library refreshed');
      await invoke('finish');
    }
  } catch (error) {
    await invoke('fail', String(error));
  }
})();
