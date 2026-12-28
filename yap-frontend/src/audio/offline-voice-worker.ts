import {
  speak_offline,
  type OfflineSpeech,
} from "../../../yap-frontend-rs/pkg";

export type SpeakRequest = { id: number; speech: OfflineSpeech };
export type SpeakResponse = { id: number } & (
  | { bytes: Uint8Array<ArrayBuffer>; mime_type: string }
  | { error: string }
);
const send = (message: SpeakResponse, transfer: Transferable[] = []) =>
  self.postMessage(message, { transfer });

self.onmessage = async ({ data }: MessageEvent<SpeakRequest>) => {
  try {
    const result = await speak_offline(data.speech);
    const bytes = result.bytes as Uint8Array<ArrayBuffer>;
    send({ id: data.id, bytes, mime_type: result.mime_type }, [bytes.buffer]);
  } catch (error) {
    send({ id: data.id, error: String(error) });
  }
};
