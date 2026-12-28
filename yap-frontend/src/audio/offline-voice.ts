import type { OfflineSpeech } from "../../../yap-frontend-rs/pkg";
import type { SpeakRequest, SpeakResponse } from "./offline-voice-worker";

// Kept once started: the next line then needn't load the voice again.
let worker: Worker | undefined;
let nextId = 0;

/** Speak with the on-device voice, off the main thread. */
export function speakOffline(
  speech: OfflineSpeech,
): Promise<{ bytes: Uint8Array<ArrayBuffer>; mime_type: string }> {
  worker ??= new Worker(new URL("./offline-voice-worker.ts", import.meta.url), {
    type: "module",
  });
  const voice = worker;
  const id = nextId++;
  return new Promise((resolve, reject) => {
    const settle = new AbortController();
    const options = { signal: settle.signal };
    voice.addEventListener(
      "message",
      ({ data }: MessageEvent<SpeakResponse>) => {
        if (data.id !== id) return;
        settle.abort();
        if ("error" in data) reject(new Error(data.error));
        else resolve(data);
      },
      options,
    );
    voice.addEventListener(
      "error",
      (event) => {
        settle.abort();
        worker = undefined;
        reject(new Error(event.message));
      },
      options,
    );
    voice.postMessage({ id, speech } satisfies SpeakRequest);
  });
}
