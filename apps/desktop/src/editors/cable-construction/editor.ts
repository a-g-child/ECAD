import { ConstructionCamera } from './viewport';
import { choice, inspectConstruction } from './inspector';
import { resizeCataloguePanes } from '../../shared/controls/catalogue-panes';
import { element, tool, closeButton } from '../../shared/controls/ui';
import { graphic } from './views';
import {
  container,
  kinds,
  part,
  preset,
  presets,
  problem,
  subtree,
  type Part,
  type Kind,
} from './model';
import { hasCoreSlot } from './model';
import './editor.css';
function button(label: string, run: () => void) {
  const b = element('button', 'command-button', label);
  b.type = 'button';
  b.onclick = run;
  return b;
}
export function editConstruction(initial: Part[], apply: (nodes: Part[]) => void) {
  let nodes = structuredClone(initial),
    selected = new Set<string>([nodes[0]?.id]),
    mode = localStorage.getItem('ecad.construction.view') ?? 'Stacked';
  const cameras = [new ConstructionCamera(), new ConstructionCamera()];
  const undo: Part[][] = [],
    redo: Part[][] = [];
  const dlg = element('dialog', 'construction-editor'),
    toolbar = element('div', 'construction-tools'),
    body = element('div', 'construction-body'),
    tree = element('section', 'construction-tree'),
    views = element('section', 'construction-views'),
    inspector = element('section', 'construction-inspector'),
    footer = element('footer'),
    status = element('span');
  dlg.setAttribute('aria-label', 'Cable Construction Editor');
  const cancel = () => dlg.close(),
    done = button('Apply construction', () => {
      if (!problem(nodes)) {
        apply(nodes);
        dlg.close();
      }
    });
  const title = element('header', 'pane-header', 'Cable Construction Editor');
  const close = closeButton('Close construction editor');
  close.onclick = cancel;
  title.append(toolbar, close);
  footer.append(status, button('Cancel', cancel), done);
  body.append(tree, views, inspector);
  dlg.append(title, body, footer);
  document.body.append(dlg);
  const releasePanes = resizeCataloguePanes(body, 'construction');
  dlg.onclose = () => {
    releasePanes();
    dlg.remove();
  };
  dlg.onkeydown = (e) => {
    e.stopPropagation();
    if (
      (e.ctrlKey || e.metaKey) &&
      e.key.toLowerCase() === 'z' &&
      !(e.target instanceof HTMLInputElement)
    ) {
      e.preventDefault();
      history(e.shiftKey);
    }
  };
  function checkpoint() {
    undo.push(structuredClone(nodes));
    if (undo.length > 80) undo.shift();
    redo.length = 0;
  }
  function history(forward: boolean) {
    const from = forward ? redo : undo,
      to = forward ? undo : redo;
    if (!from.length) return;
    to.push(nodes);
    nodes = from.pop()!;
    selected = new Set([...selected].filter((id) => nodes.some((n) => n.id === id)));
    render();
  }
  function select(id: string, extend: boolean) {
    if (!extend) selected.clear();
    if (extend && selected.has(id)) selected.delete(id);
    else selected.add(id);
    render();
  }
  function active() {
    return nodes.find((n) => selected.has(n.id));
  }
  function selectedRoots() {
    return nodes.filter(
      (n) =>
        selected.has(n.id) &&
        !nodes.some((p) => p !== n && selected.has(p.id) && subtree(nodes, p.id).includes(n)),
    );
  }
  function add(kind: Kind) {
    checkpoint();
    const current = active(),
      parent = current && container(current) ? current.id : (current?.parent ?? null),
      n = part(kind, parent);
    if (container(n) && current && (!container(current) || selected.size > 1)) {
      const roots = selectedRoots();
      n.parent = current.parent;
      if (roots.every((r) => r.parent === n.parent)) roots.forEach((r) => (r.parent = n.id));
    }
    nodes.push(n);
    selected = new Set([n.id]);
    render();
  }
  function move(step: number) {
    const n = active();
    if (!n || selected.size !== 1) return;
    const peers = nodes.filter((p) => p.parent === n.parent);
    const target = peers[peers.indexOf(n) + step];
    if (!target) return;
    checkpoint();
    const i = nodes.indexOf(n),
      j = nodes.indexOf(target);
    [nodes[i], nodes[j]] = [nodes[j], nodes[i]];
    render();
  }
  function duplicate() {
    checkpoint();
    const roots = selectedRoots(),
      ids = new Set<string>();
    for (const root of roots) {
      const copies = [root, ...subtree(nodes, root.id)],
        map = new Map(copies.map((n) => [n.id, crypto.randomUUID()]));
      for (const original of copies) {
        const n = structuredClone(original);
        n.id = map.get(n.id)!;
        n.parent = map.get(n.parent ?? '') ?? n.parent;
        if (n.fields.bond_to) n.fields.bond_to = map.get(n.fields.bond_to) ?? n.fields.bond_to;
        n.name += ' copy';
        n.physical.mark = '';
        nodes.push(n);
        if (original === root) ids.add(n.id);
      }
    }
    selected = ids;
    render();
  }
  function remove() {
    checkpoint();
    const gone = new Set(
      selectedRoots()
        .flatMap((n) => [n, ...subtree(nodes, n.id)])
        .map((n) => n.id),
    );
    nodes = nodes.filter((n) => !gone.has(n.id));
    selected.clear();
    render();
  }
  function graphics() {
    views.replaceChildren();
    views.dataset.mode = mode;
    if (mode === 'Schedule') {
      const table = element('table');
      const header = table.createTHead().insertRow();
      for (const h of ['Core', 'Reference', 'Insulation', 'Area (mm²)', 'Group'])
        header.append(element('th', '', h));
      for (const n of nodes.filter(hasCoreSlot)) {
        const tr = table.insertRow();
        tr.classList.toggle('selected', selected.has(n.id));
        tr.tabIndex = 0;
        tr.onclick = (e) => select(n.id, e.shiftKey);
        tr.onkeydown = (e) => {
          if (e.key === 'Enter') select(n.id, e.shiftKey);
        };
        for (const v of [
          n.name,
          n.physical.mark,
          n.physical.colours.join('/'),
          n.physical.area_mm2,
          nodes.find((p) => p.id === n.parent)?.name,
        ])
          tr.insertCell().textContent = v ?? '';
      }
      const head = element('div', 'construction-pane-tools');
      head.append(element('h3', '', 'Core schedule'), numberCores, sequence);
      views.append(head, table);
      return;
    }
    for (const side of [false, true]) {
      if ((mode === 'Cross-section' && side) || (mode === 'Cutaway' && !side)) continue;
      const region = element('section');
      const svg = graphic(nodes, selected, side, select) as SVGSVGElement;
      cameras[Number(side)].attach(svg);
      const label = side ? 'Longitudinal cutaway' : 'Cross-section';
      const head = element('div', 'construction-pane-tools');
      head.append(
        element('h3', '', label),
        tool('Fit ' + label.toLowerCase(), 'fit', () => {
          cameras[Number(side)].fit();
          graphics();
        }),
      );
      region.append(head, svg);
      views.append(region);
    }
  }
  function refresh() {
    tree.replaceChildren(element('h3', '', 'Construction'), treeTools);
    const current = active();
    const peers = nodes.filter((n) => n.parent === current?.parent);
    earlier.disabled = !current || selected.size !== 1 || peers.indexOf(current) <= 0;
    later.disabled = !current || selected.size !== 1 || peers.indexOf(current) >= peers.length - 1;
    copy.disabled = trash.disabled = !selected.size;
    function branch(parent: string | null, depth: number) {
      for (const n of nodes.filter((p) => p.parent === parent)) {
        const b = button(n.name, () => {});
        b.style.paddingInlineStart = 8 + depth * 12 + 'px';
        b.setAttribute('aria-pressed', String(selected.has(n.id)));
        b.onclick = (e) => select(n.id, e.shiftKey);
        tree.append(b);
        branch(n.id, depth + 1);
      }
    }
    branch(null, 0);
    graphics();
    const issue = problem(nodes);
    status.textContent =
      issue || nodes.filter(hasCoreSlot).length + ' cores · Schematic construction';
    status.classList.toggle('settings-error', !!issue);
    done.disabled = !!issue;
    undoButton.disabled = !undo.length;
    redoButton.disabled = !redo.length;
  }
  function render() {
    refresh();
    inspectConstruction(inspector, nodes, selected, checkpoint, refresh, render);
  }
  const treeTools = element('div', 'construction-pane-tools tree-actions');
  const addMenu = choice(
    'Add construction element',
    [['', 'Add element…'], ...Object.entries(kinds)],
    '',
    (value) => {
      addMenu.value = '';
      if (value) add(value as Kind);
    },
  );
  const earlier = tool('Earlier', 'up', () => move(-1)),
    later = tool('Later', 'down', () => move(1)),
    copy = tool('Duplicate', 'duplicate', duplicate),
    trash = tool('Remove', 'delete', remove);
  treeTools.append(addMenu, earlier, later, copy, trash);
  const undoButton = tool('Undo', 'undo', () => history(false)),
    redoButton = tool('Redo', 'redo', () => history(true));
  toolbar.append(
    undoButton,
    redoButton,
    choice(
      'Construction preset',
      [['', 'Presets…'], ...presets.map((p) => [p, p] as [string, string])],
      '',
      (v) => {
        if (!v) return;
        checkpoint();
        nodes = preset(v);
        selected = new Set([nodes[0].id]);
        render();
        presetsMenu.value = '';
      },
    ),
    choice(
      'View layout',
      ['Stacked', 'Side by side', 'Cross-section', 'Cutaway', 'Schedule'].map((v) => [v, v]),
      mode,
      (v) => {
        mode = v;
        localStorage.setItem('ecad.construction.view', v);
        render();
      },
    ),
  );
  const numberCores = tool('Number cores', 'numbering', () => {
    checkpoint();
    const subset = nodes.filter((n) => hasCoreSlot(n) && (selected.size < 2 || selected.has(n.id)));
    subset.forEach((n, i) => (n.physical.mark = String(i + 1)));
    render();
  });
  const sequence = tool('Colour sequence', 'appearance', () => {
    checkpoint();
    const colours = [
      'Brown',
      'Red',
      'Orange',
      'Yellow',
      'Green',
      'Blue',
      'Violet',
      'Grey',
      'White',
      'Black',
    ];
    const cores = nodes.filter((n) => hasCoreSlot(n) && (selected.size < 2 || selected.has(n.id)));
    cores.forEach((n, i) => (n.physical.colours = [colours[i % colours.length]]));
    render();
  });
  for (const [key, label] of [
    ['tree', 'Construction tree'],
    ['inspector', 'Properties pane'],
  ]) {
    const toggle = tool(label, key === 'tree' ? 'hierarchy' : 'properties', () => {
      const collapsed = body.classList.toggle('hide-' + key);
      toggle.setAttribute('aria-pressed', String(!collapsed));
      localStorage.setItem('ecad.construction.hide-' + key, String(collapsed));
    });
    const hidden = localStorage.getItem('ecad.construction.hide-' + key) === 'true';
    body.classList.toggle('hide-' + key, hidden);
    toggle.setAttribute('aria-pressed', String(!hidden));
    toolbar.append(toggle);
  }
  const presetsMenu = toolbar.querySelector<HTMLSelectElement>(
    '[aria-label="Construction preset"]',
  )!;
  render();
  dlg.showModal();
}
