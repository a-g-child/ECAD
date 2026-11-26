/** Explicit ownership commands complete within the caller's shared operation lock. */
import type { Reply } from '../bridge/types';
import { send, inputId } from '../bridge/transport';
/** Consume only the core-captured occurrence proposal; failures release that exact proposal. */
export async function commitOwnership(row: NonNullable<Reply['ownership']>): Promise<Reply> {
  const token = row.token;
  try {
    return await send({ type: 'ownership_commit', token, input: inputId() });
  } catch (error) {
    await send({ type: 'ownership_cancel', token, input: inputId() }).catch(() => {});
    throw error;
  }
}
