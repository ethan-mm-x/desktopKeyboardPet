import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

export interface Point {
  x: number;
  y: number;
}

const POLL_MS = 50;

/** Cursor in pet-window logical px; null when unknown (hidden / not in tauri). */
export const cursor = ref<Point | null>(null);

let timer: ReturnType<typeof setInterval> | null = null;
let busy = false;

async function poll() {
  if (busy || document.hidden) return;
  busy = true;
  try {
    const [x, y] = await invoke<[number, number]>("pet_cursor");
    cursor.value = { x, y };
  } catch {
    cursor.value = null;
  } finally {
    busy = false;
  }
}

export function startCursorPoll() {
  if (!timer) timer = setInterval(poll, POLL_MS);
}

export function stopCursorPoll() {
  if (timer) clearInterval(timer);
  timer = null;
  cursor.value = null;
}
