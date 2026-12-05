/** Validate the native window projection through the same bridge-version contract. */
import { validateReply, type Context, type Snapshot } from '../bridge/types';
export { errorText, syncInput } from '../bridge/transport';
export function validateWindowState(value: unknown): {
  sequence: string;
  context: Context | null;
  reply: { snapshot: Snapshot };
  opening: string;
  publish: boolean;
  placing: boolean;
  new_cable: boolean;
  mapping_symbol: string | null;
  mapping_part: string | null;
} {
  if (!value || typeof value !== 'object') throw new Error('Missing library window state');
  const state = value as {
    sequence: string;
    context: Context | null;
    reply: unknown;
    opening: string;
    publish: boolean;
    placing: boolean;
    new_cable: boolean;
    mapping_symbol: string | null;
    mapping_part: string | null;
  };
  const reply = validateReply(state.reply);
  if (!reply.snapshot || !/^\d+$/.test(state.sequence) || !/^\d+$/.test(state.opening))
    throw new Error('Invalid library window projection');
  return { ...state, reply: { snapshot: reply.snapshot } };
}
