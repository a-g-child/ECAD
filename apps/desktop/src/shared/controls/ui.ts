import { iconPaths, type IconName } from './icons';
/** Shared controls: text is always assigned as textContent, including imported project labels. */
export function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = '',
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

export function icon(name: IconName): SVGSVGElement {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  svg.classList.add('icon');
  const path = document.createElementNS(svg.namespaceURI, 'path');
  if (!Object.hasOwn(iconPaths, name)) throw new Error(`Unknown icon: ${name}`);
  const data = iconPaths[name];
  svg.dataset.icon = name;
  path.setAttribute('d', data);
  svg.append(path);
  return svg;
}
export function tool(label: string, name: IconName, callback: () => void) {
  const button = element('button', 'tool');
  button.type = 'button';
  button.title = label;
  button.setAttribute('aria-label', label);
  button.append(icon(name));
  button.addEventListener('click', callback);
  return button;
}

/** Header dismissal with the same name for pointer and assistive-technology users. */
export function closeButton(label = 'Close') {
  const button = element('button', 'tool view-close');
  button.type = 'button';
  button.title = label;
  button.setAttribute('aria-label', label);
  button.append(icon('close'));
  return button;
}

/** A raised command. An empty caption displays only the labelled glyph. */
export function commandButton(label: string, glyph: IconName, caption = label) {
  const button = element('button', 'command-button');
  button.type = 'button';
  button.title = label;
  button.setAttribute('aria-label', label);
  button.append(icon(glyph));
  if (caption) button.append(caption);
  else button.classList.add('icon-only');
  return button;
}
