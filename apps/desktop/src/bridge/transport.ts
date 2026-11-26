/** One serialized request stream; both desktop IPC and the browser harness call the real Rust bridge. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { validateReply, type Reply } from './types';
export const native = isTauri();
let tail: Promise<unknown> = Promise.resolve();
let input = 0n;
let connection: Promise<string> | null = null;
export function nativeClient() {
  return (connection ??= invoke<string>('connect_window'));
}
export function syncInput(next: string) {
  const observed = BigInt(next) - 1n;
  if (observed > input) input = observed;
}
export function inputId() {
  input += 1n;
  return input.toString();
}
export function send(request: object): Promise<Reply> {
  const operation = tail
    .catch(() => undefined)
    .then(async () => {
      if (native)
        return windowReply(
          await invoke<WindowReply>('bridge', { request, client: await nativeClient() }),
        );
      const response = await fetch('/bridge', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(request),
      });
      const body = await response.json();
      if (body.error) throw body.error;
      return validateReply(body.ok);
    });
  tail = operation;
  return operation;
}
export async function chooseFile(save: boolean): Promise<Reply | null> {
  if (!native)
    throw new Error(
      'File choosers are available in the desktop app. The browser harness uses a temporary project.',
    );
  const reply = await invoke<WindowReply | null>('choose_file', { save });
  return reply === null ? null : windowReply(reply);
}
export function errorText(error: unknown): string {
  const message =
    error && typeof error === 'object' && 'message' in error
      ? String(error.message)
      : String(error);
  return message;
}

/** Native window envelopes are ordered across both webviews, independently of local inputs. */
export interface WindowReply {
  sequence: string;
  reply: unknown;
  destination: import('./types').Context | null;
}
export function windowReply(envelope: WindowReply): Reply {
  return {
    ...validateReply(envelope.reply),
    host_sequence: envelope.sequence,
    host_destination: envelope.destination ?? undefined,
  };
}

/** Native paths remain host-owned; browser hosts receive only a fresh CSV payload. */
export async function exportWireList(token: string): Promise<Reply> {
  if (native)
    return windowReply(
      await invoke<WindowReply>('choose_wire_list', { token, client: await nativeClient() }),
    );
  const reply = await send({ type: 'report_export', token, cancel: false, input: inputId() });
  const output = reply.wire_export;
  if (!output || output.csv === null) throw new Error('No current CSV report to download');
  const url = URL.createObjectURL(new Blob([output.csv], { type: 'text/csv;charset=utf-8' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = output.filename;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return {
    ...reply,
    message:
      output.filename === 'device-bom.csv'
        ? 'Device BOM exported'
        : output.filename === 'cable-bom.csv'
          ? 'Cable BOM exported'
          : output.filename === 'cable-core-mapping.csv'
            ? 'Cable core mapping exported'
            : output.filename === 'cable-structure.csv'
              ? 'Cable structure downloaded'
              : output.filename === 'terminal-bridges.csv'
                ? 'Terminal bridges downloaded'
                : output.filename === 'device-inventory.csv'
                  ? 'Device inventory downloaded'
                  : 'Wire list downloaded',
  };
}
