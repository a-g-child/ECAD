/** Two keyboard and pointer dividers share the available width with the result list. */
import { element } from './ui';

export function resizeCataloguePanes(
  root: HTMLElement,
  library: 'symbol' | 'cable' | 'construction' | 'manufacturer',
) {
  const panes = Array.from(root.children) as HTMLElement[];
  const key = `ecad.${library}-panes.v1`;
  const defaults = library === 'symbol' ? [22, 29] : [20, 36];
  let shares = [...defaults];
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(key) ?? 'null');
    if (
      Array.isArray(saved) &&
      saved.length === 2 &&
      saved.every((n) => Number.isFinite(n) && n > 0) &&
      saved[0] + saved[1] < 100
    )
      shares = saved;
  } catch {
    /* Use the session layout. */
  }
  const handles = [library === 'construction' ? 'hierarchy' : 'categories', 'inspector'].map(
    (name, index) => {
      const handle = element('div', 'catalogue-pane-divider');
      handle.tabIndex = 0;
      handle.title = `Resize ${library} ${name} pane`;
      handle.setAttribute('role', 'separator');
      handle.setAttribute('aria-orientation', 'vertical');
      handle.setAttribute('aria-label', handle.title);
      root.insertBefore(handle, panes[index + 1]);
      return handle;
    },
  );
  function sizes() {
    const width = Math.max(1, root.clientWidth - 10);
    const leftMin = Math.min(128, width * 0.18),
      rightMin = Math.min(216, width * 0.27),
      centerMin = Math.min(174, width * 0.25);
    const left = Math.max(
      leftMin,
      Math.min((shares[0] * width) / 100, width - rightMin - centerMin),
    );
    const right = Math.max(rightMin, Math.min((shares[1] * width) / 100, width - left - centerMin));
    return { width, left, right, leftMin, rightMin, centerMin };
  }
  function render() {
    const { width, left, right, leftMin, rightMin, centerMin } = sizes();
    root.style.gridTemplateColumns = `${left}px 5px minmax(0,1fr) 5px ${right}px`;
    for (const [i, handle] of handles.entries()) {
      handle.setAttribute('aria-valuenow', String(Math.round(i ? right : left)));
      handle.setAttribute('aria-valuemin', String(Math.round(i ? rightMin : leftMin)));
      handle.setAttribute(
        'aria-valuemax',
        String(Math.round(width - centerMin - (i ? left : right))),
      );
      handle.setAttribute('aria-valuetext', Math.round(i ? right : left) + ' pixels');
    }
  }
  function persist() {
    try {
      localStorage.setItem(key, JSON.stringify(shares));
    } catch {
      /* Session only. */
    }
  }
  handles.forEach((handle, i) => {
    let drag: { x: number; size: number; original: number[] } | null = null;
    function adjust(size: number) {
      const { width, left, right, leftMin, rightMin, centerMin } = sizes();
      const next = Math.max(
        i ? rightMin : leftMin,
        Math.min(size, width - centerMin - (i ? left : right)),
      );
      shares = i
        ? [(100 * left) / width, (100 * next) / width]
        : [(100 * next) / width, (100 * right) / width];
      render();
    }
    handle.onpointerdown = (e) => {
      if (e.button !== 0) return;
      const { left, right } = sizes();
      drag = { x: e.clientX, size: i ? right : left, original: [...shares] };
      handle.setPointerCapture(e.pointerId);
      handle.focus();
      e.preventDefault();
    };
    handle.onpointermove = (e) => {
      if (drag) adjust(drag.size + (e.clientX - drag.x) * (i ? -1 : 1));
    };
    handle.onpointerup = (e) => {
      if (drag) {
        adjust(drag.size + (e.clientX - drag.x) * (i ? -1 : 1));
        drag = null;
        persist();
      }
    };
    handle.onlostpointercapture = () => {
      if (drag) {
        shares = drag.original;
        drag = null;
        render();
      }
    };
    handle.onkeydown = (e) => {
      if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) return;
      const { left, right } = sizes();
      adjust(
        e.key === 'Home'
          ? 0
          : e.key === 'End'
            ? Infinity
            : (i ? right : left) + (e.key === 'ArrowLeft' ? -12 : 12) * (i ? -1 : 1),
      );
      e.preventDefault();
      e.stopPropagation();
      persist();
    };
    handle.ondblclick = () => {
      shares = [...defaults];
      render();
      persist();
    };
  });
  const observer = new ResizeObserver(render);
  observer.observe(root);
  render();
  return () => observer.disconnect();
}
