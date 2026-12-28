// Not a static import: the module would wait for the WASM before it listens, and
// the message that started this worker would be lost.
const pkg = import("../../../yap-frontend-rs/pkg");

export type SpeakRequest = { id: number; speech: string };
export type SpeakResponse = { id: number } & (
  | { bytes: Uint8Array<ArrayBuffer> }
  | { error: string }
);
const send = (message: SpeakResponse, transfer: Transferable[] = []) =>
  self.postMessage(message, { transfer });

self.onmessage = async ({ data }: MessageEvent<SpeakRequest>) => {
  try {
    const { speak_offline } = await pkg;
    const bytes = (await speak_offline(data.speech)) as Uint8Array<ArrayBuffer>;
    send({ id: data.id, bytes }, [bytes.buffer]);
  } catch (error) {
    send({ id: data.id, error: String(error) });
  }
};
