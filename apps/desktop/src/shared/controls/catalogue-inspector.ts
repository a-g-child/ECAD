import { element } from './ui';
import './catalogue-inspector.css';

/** Scroll the selected item's fields independently of its save and revert commands. */
export function catalogueInspector(
  className: string,
  content: HTMLElement[],
  actions: HTMLElement,
) {
  const pane = element('section', 'catalogue-inspector ' + className);
  const body = element('div', 'catalogue-inspector-body');
  body.append(...content);
  actions.classList.add('settings-actions');
  pane.append(body, actions);
  return pane;
}
