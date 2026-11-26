/** Workspace palette for cable overview strokes, keyed by functional class. */
export const classColours = new Map([
  ['SDI / Video', '#74409c'],
  ['Data', '#176cb0'],
  ['Power', '#a63a22'],
  ['Control', '#187564'],
]);
const storageKey = 'ecad.cable-class-colours.v1';
const key = (name: string) => name.trim().toLowerCase();
const variable = (name: string) =>
  '--cable-class-' + Array.from(key(name), (c) => c.codePointAt(0)!.toString(16)).join('-');
const palette = new Map<string, string>();
try {
  const rows: unknown = JSON.parse(localStorage.getItem(storageKey) ?? '[]');
  if (Array.isArray(rows))
    for (const row of rows)
      if (
        Array.isArray(row) &&
        typeof row[0] === 'string' &&
        typeof row[1] === 'string' &&
        /^#[0-9a-f]{6}$/i.test(row[1])
      )
        palette.set(key(row[0]), row[1]);
} catch {
  /* An unavailable preference store still permits drawing with the standard palette. */
}
function defaultColour(name: string) {
  return [...classColours].find(([k]) => key(k) === key(name))?.[1];
}
export function classColour(name: string) {
  return palette.get(key(name)) ?? defaultColour(name);
}
export function overviewStroke(name: string) {
  if (!name) return 'currentColor';
  const prop = variable(name),
    colour = palette.get(key(name));
  if (colour) document.documentElement.style.setProperty(prop, colour);
  return `var(${prop}, ${defaultColour(name) ?? 'currentColor'})`;
}
export function setClassColour(name: string, colour: string | null) {
  const next = new Map(palette);
  if (colour) next.set(key(name), colour);
  else next.delete(key(name));
  localStorage.setItem(storageKey, JSON.stringify([...next]));
  if (colour) {
    palette.set(key(name), colour);
    document.documentElement.style.setProperty(variable(name), colour);
  } else {
    palette.delete(key(name));
    document.documentElement.style.removeProperty(variable(name));
  }
}
