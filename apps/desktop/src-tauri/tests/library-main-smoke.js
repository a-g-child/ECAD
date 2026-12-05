(async () => {
  const invoke = (operation, message) =>
    window.__TAURI_INTERNALS__.invoke('native_smoke', { operation, message });
  const until = async (f) => {
    const end = Date.now() + 45000;
    while (Date.now() < end) {
      if (await f()) return;
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error(
      'Main smoke timed out: ' + document.querySelector('.status-message')?.textContent,
    );
  };
  const button = (name) =>
    [...document.querySelectorAll('button')].find((b) => b.getAttribute('aria-label') === name);
  let phase = 'initial';
  try {
    await until(() => button('Symbol library') && !button('Symbol library').disabled);
    phase = 'wire-list export availability';
    const exportAction = (await invoke('probe')).state.reply.snapshot.actions.find(
      (a) => a.id === 'reports.wires.export',
    );
    if (!exportAction?.enabled || !document.querySelector('[data-action="reports.wires.export"]'))
      throw new Error('Native workspace has no available wire-list export');
    phase = 'open';
    button('Symbol library').click();
    await until(async () => {
      const p = await invoke('probe');
      return p.stage === 1 && !p.windows.includes('symbol-library');
    });
    phase = 'main editor handoff';
    await until(() => button('Discard symbol draft') && !button('Discard symbol draft').disabled);
    // Closing the library must retain an unrelated dirty main-window symbol draft.
    let p = await invoke('probe');
    if (!p.dirty || !p.state.reply.snapshot.symbol_editor)
      throw new Error('Closing library lost the main draft');
    phase = 'retained sessions';
    const retained = p.state.reply.snapshot.symbol_tab.session;
    phase = 'save as new';
    await until(() => !button('Save as new symbol').disabled);
    button('Save as new symbol').click();
    await until(() => document.querySelector('dialog[open][aria-label="Save as new symbol"]'));
    const copyDialog = document.querySelector('dialog[open][aria-label="Save as new symbol"]');
    const copyName = copyDialog.querySelector('[aria-label="New symbol name"]');
    copyName.value = 'Native independent copy';
    copyName.dispatchEvent(new Event('input', { bubbles: true }));
    [...copyDialog.querySelectorAll('button')]
      .find((b) => b.textContent === 'Save new symbol')
      .click();
    await until(async () => {
      const s = (await invoke('probe')).state.reply.snapshot;
      return (
        s.symbol_tabs.length === 2 &&
        s.symbol_editor.name === 'Native independent copy' &&
        !s.symbol_editor.dirty
      );
    });
    phase = 'context editor close';
    await until(() => !button('Close symbol editor').disabled);
    button('Close symbol editor').click();
    await until(async () => !(await invoke('probe')).state.reply.snapshot.symbol_editor);
    phase = 'restore sheet tab';
    await until(() => {
      const sourceTab = document.querySelector(
        `[role="tab"][data-editor-key="symbol:${retained}"]`,
      );
      return sourceTab && !sourceTab.disabled;
    });
    document.querySelector(`[role="tab"][data-editor-key="symbol:${retained}"]`).click();
    await until(
      async () => (await invoke('probe')).state.reply.snapshot.symbol_tab?.session === retained,
    );
    phase = 'retained sessions';

    await until(() => !button('New symbol definition').disabled);
    button('New symbol definition').click();
    await until(async () => (await invoke('probe')).state.reply.snapshot.symbol_tabs.length === 2);
    const blank = (await invoke('probe')).state.reply.snapshot.symbol_editor;
    if (blank.pins.length || blank.artwork.length || blank.issues.length !== 2)
      throw new Error('New symbol must start as an unpublished blank draft');
    await until(
      () => document.querySelector('.quick-access [data-action="document.save"]').disabled,
    );
    await until(() => !button('Validate symbol').disabled);
    button('Validate symbol').click();
    await until(() => document.activeElement?.getAttribute('data-symbol-issue') === 'artwork');

    await until(() => !button('Discard symbol draft').disabled);
    button('Discard symbol draft').click();
    await until(async () => {
      const s = (await invoke('probe')).state.reply.snapshot;
      return s.symbol_tabs.length === 1 && !s.symbol_editor;
    });
    if (!(await invoke('probe')).dirty)
      throw new Error('Inactive retained draft lost the native dirty guard');
    await invoke('attempt-exit');
    await until(() => document.querySelector('dialog[open][aria-label="Close ŒCAD"]'));
    [...document.querySelectorAll('dialog[open][aria-label="Close ŒCAD"] button')]
      .find((b) => b.textContent === 'Return to editing').click();
    const tab = () => document.querySelector(`[role="tab"][data-editor-key="symbol:${retained}"]`);
    await until(() => tab() && !tab().disabled);
    tab().click();
    await until(async () => (await invoke('probe')).state.reply.snapshot.symbol_editor);
    phase = 'pin presentation';
    const pinButton = [...document.querySelectorAll('button.tree-item')].find(
      (b) => b.textContent === 'Pin 1',
    );
    if (!pinButton) throw new Error('Missing pin explorer entry');
    pinButton.click();
    await until(() => document.querySelector('[aria-label="Pin facing"]'));
    const facing = document.querySelector('[aria-label="Pin facing"]');
    facing.focus();
    facing.value = 'up';
    facing.dispatchEvent(new Event('input', { bubbles: true }));
    facing.dispatchEvent(new Event('change', { bubbles: true }));
    await until(
      async () =>
        (await invoke('probe')).state.reply.snapshot.symbol_editor.pins.find((p) => p.label === '1')
          .facing === 'up',
    );
    const lead = document.querySelector('input[aria-label^="Pin lead length"]');
    lead.focus();
    lead.value = '3 mm';
    lead.dispatchEvent(new Event('input', { bubbles: true }));
    button('Apply symbol properties').click();
    await until(
      async () =>
        (await invoke('probe')).state.reply.snapshot.symbol_editor.pins.find((p) => p.label === '1')
          .lead_length === '3000',
    );
    phase = 'connector style and identifier';
    await until(() => {
      const field = document.querySelector('[aria-label="Connector style"]');
      return field && !field.closest('[inert]');
    });
    const marker = document.querySelector('[aria-label="Connector style"]');
    marker.focus();
    marker.value = 'triangle';
    marker.dispatchEvent(new Event('input', { bubbles: true }));
    marker.dispatchEvent(new Event('change', { bubbles: true }));
    await until(
      async () =>
        (await invoke('probe')).state.reply.snapshot.symbol_editor.pins.find((p) => p.label === '1')
          .marker === 'triangle',
    );
    await until(
      () => !document.querySelector('input[aria-label^="Identifier offset X"]').closest('[inert]'),
    );
    const offset = document.querySelector('input[aria-label^="Identifier offset X"]');
    offset.focus();
    offset.value = '2 mm';
    offset.dispatchEvent(new Event('input', { bubbles: true }));
    button('Apply symbol properties').click();
    await until(
      async () =>
        (await invoke('probe')).state.reply.snapshot.symbol_editor.pins.find((p) => p.label === '1')
          .label_offset[0] === '2000',
    );
    await until(
      () => !!document.querySelector('#symbol-editor-panel [data-pin-marker="triangle"]'),
    );
    await until(() => !button('Symbol grid settings').disabled);
    button('Symbol grid settings').click();
    await until(() => document.querySelector('dialog[open][aria-label="Drawing grid settings"]'));
    const gridDialog = document.querySelector('dialog[open][aria-label="Drawing grid settings"]');
    const snap = [...gridDialog.querySelectorAll('label')]
      .find((n) => n.textContent.includes('Snap to grid'))
      .querySelector('input');
    if (!snap || !gridDialog.querySelector('h3').textContent.includes('Symbol'))
      throw new Error('Grid settings did not target the symbol editor');
    [...gridDialog.querySelectorAll('button')].find((b) => b.textContent === 'Cancel').click();
    await until(() => !button('Symbol library').disabled);
    phase = 'reopen';
    button('Symbol library').click();
    await until(async () => (await invoke('probe')).stage === 2);
    // Open again reuses the one existing window rather than replacing its webview.
    await until(() => !button('Symbol library').disabled);
    button('Symbol library').click();
    await until(async () => (await invoke('probe')).windows.length === 2);
    phase = 'quit guard';
    await invoke('trace', phase);
    await invoke('attempt-exit');
    await invoke('trace', 'exit call returned');
    await until(() => document.querySelector('dialog[open][aria-label="Close ŒCAD"]'));
    [...document.querySelectorAll('dialog[open][aria-label="Close ŒCAD"] button')]
      .find((b) => b.textContent === 'Return to editing').click();
    phase = 'discard';
    await until(() => !button('Discard symbol draft').disabled);
    button('Discard symbol draft').click();
    await until(async () => !(await invoke('probe')).dirty);
    phase = 'placement handoff';
    await invoke('place');
    const pointerPanel = () => document.querySelector('.symbol-bar:not([hidden])');
    const placementButton = name => [...(pointerPanel()?.querySelectorAll('button:enabled') ?? [])]
      .find(b => b.textContent === name);
    await until(() => placementButton('Cancel'));
    await until(async () => !(await invoke('probe')).windows.includes('symbol-library'));
    placementButton('Cancel').click();
    await until(() => !pointerPanel());
    if ((await invoke('probe')).dirty)
      throw new Error('Cancelled library placement changed the project');
    const sceneBeforePlacement = (await invoke('probe')).state.reply.snapshot.scene;
    phase = 'placed symbol revision review';
    button('Symbol library').click();
    await until(async () => (await invoke('probe')).windows.includes('symbol-library'));
    await invoke('place');
    await until(() => placementButton('Apply'));
    const designation = pointerPanel().querySelector('.symbol-designation-input');
    designation.value = '-NATIVE-ADOPT';
    designation.dispatchEvent(new Event('input', { bubbles: true }));
    await until(() => placementButton('Apply'));
    placementButton('Apply').click();
    await until(async () =>
      (await invoke('probe')).state.reply.snapshot.scene.some(
        (r) => r.shape === 'symbol' && r.label === '-NATIVE-ADOPT',
      ),
    );
    await until(() => !pointerPanel());
    const placed = (await invoke('probe')).state.reply.snapshot.scene.find(
      (r) => r.shape === 'symbol' && r.label === '-NATIVE-ADOPT',
    );
    const revision = (await invoke('probe')).state.reply.snapshot.revision;
    await until(() => !button('Drawing actions').disabled);
    await invoke(
      'trace',
      'before context menu ' +
        JSON.stringify({
          dialogs: [...document.querySelectorAll('dialog[open]')].map((d) =>
            d.getAttribute('aria-label'),
          ),
          editor: (await invoke('probe')).state.reply.snapshot.symbol_editor?.name,
        }),
    );
    document
      .querySelector(`[data-object="symbol:${placed.target.id}"] .symbol-bounds`)
      .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
    phase = 'placed symbol edit';
    await until(() => document.querySelector('dialog[open][aria-label="Symbol menu"]'));
    phase = 'context editor activation';
    await until(() => {
      const edit = document.querySelector('dialog[aria-label="Symbol menu"] button[data-action="symbol.open"]');
      return edit && !edit.disabled;
    });
    document.querySelector('dialog[aria-label="Symbol menu"] button[data-action="symbol.open"]').click();
    await until(async () => !!(await invoke('probe')).state.reply.snapshot.symbol_editor);
    if (
      (await invoke('probe')).state.reply.snapshot.symbol_editor.published !== placed.symbol.source
    )
      throw new Error('Context edit opened a different symbol revision');
    phase = 'context editor close';
    await until(() => !button('Close symbol editor').disabled);
    button('Close symbol editor').click();
    await until(async () => !(await invoke('probe')).state.reply.snapshot.symbol_editor);
    phase = 'restore sheet tab';
    await until(() =>
      document.querySelector('[role="tab"][data-editor-key^="sheet:"]:not(:disabled)'),
    );
    document.querySelector('[role="tab"][data-editor-key^="sheet:"]').click();
    phase = 'placed symbol revision review';
    await until(
      () => button('Review symbol revision') && !button('Review symbol revision').disabled,
    );
    await until(() => button('Drawing actions') && !button('Drawing actions').disabled);
    button('Drawing actions').click();
    await until(() => document.querySelector('dialog[open][aria-label="Drawing actions"]'));
    button('Review symbol revision').click();
    await until(() => document.querySelector('dialog[open][aria-label="Review symbol revision"]'));
    const review = document.querySelector('dialog[open][aria-label="Review symbol revision"]');
    await until(
      () =>
        ![...review.querySelectorAll('button')].find(
          (b) => b.textContent === 'Adopt selected revision',
        ).disabled,
    );
    if (
      !review.querySelector(
        'svg[aria-label="Proposed symbol and wire layout"] path, svg[aria-label="Proposed symbol and wire layout"] polyline',
      )
    )
      throw new Error('Native symbol update preview did not render');
    [...review.querySelectorAll('button')].find((b) => b.textContent === 'Cancel').click();
    await until(() => !review.open);
    if (
      JSON.stringify((await invoke('probe')).state.reply.snapshot.revision) !==
      JSON.stringify(revision)
    )
      throw new Error('Cancelled symbol revision review changed the project');
    const undo = document.querySelector('.quick-access [data-action="document.undo"]');
    await until(() => !undo.disabled);
    undo.click();
    await until(async () => !(await invoke('probe')).dirty);
    if (
      JSON.stringify((await invoke('probe')).state.reply.snapshot.scene) !==
      JSON.stringify(sceneBeforePlacement)
    )
      throw new Error('Native placement undo did not restore the exact scene');
    await invoke('finish');
  } catch (e) {
    await invoke(
      'fail',
      phase +
        ': ' +
        String(e) +
        ' probe ' +
        JSON.stringify({
          stage: (await invoke('probe')).stage,
          windows: (await invoke('probe')).windows,
          dirty: (await invoke('probe')).dirty,
          editor: (await invoke('probe')).state.reply.snapshot.symbol_editor?.name,
          dialogs: [...document.querySelectorAll('dialog[open]')].map((d) =>
            d.getAttribute('aria-label'),
          ),
          editDisabled: document.querySelector('dialog[aria-label="Symbol menu"] button[data-action="symbol.open"]')?.disabled,
          tabs: [...document.querySelectorAll('[role="tab"][data-editor-key]')].map((t) => [
            t.dataset.editorKey,
            t.disabled,
          ]),
        }),
    );
  }
})();
