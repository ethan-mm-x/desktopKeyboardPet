import manifest from "../assets/pet/pet.json";

// Sprite art: head faces LEFT; frames are 152x152.
export const SPRITE_SIZE = 152;

export type StateName = keyof typeof manifest.states;

interface StateDef {
  frames: string[];
  ms?: number | number[];
  loops?: number;
}

const files = import.meta.glob<string>("../assets/pet/**/*.png", {
  eager: true,
  import: "default",
});

function url(frame: string): string {
  const src = files[`../assets/pet/${frame}.png`];
  if (!src) throw new Error(`pet.json references missing frame: ${frame}`);
  return src;
}

const states = manifest.states as Record<StateName, StateDef>;

export function framesOf(state: StateName): string[] {
  return states[state].frames.map(url);
}

export function frameMs(state: StateName, i: number): number {
  const ms = states[state].ms ?? manifest.frameMs;
  return Array.isArray(ms) ? ms[i % ms.length] : ms;
}

/** Total play time of a one-shot state, or 0 for looping states. */
export function oneShotMs(state: StateName): number {
  const loops = states[state].loops ?? 0;
  if (!loops) return 0;
  const n = states[state].frames.length;
  let total = 0;
  for (let i = 0; i < n; i++) total += frameMs(state, i);
  return total * loops;
}

export const eyes = {
  state: manifest.eyes.state as StateName,
  frames: manifest.eyes.frames.map(url),
  anchors: manifest.eyes.anchors as [number, number][],
  size: manifest.eyes.size as [number, number],
  maxOffset: manifest.eyes.maxOffset as [number, number],
};

export const allFrameUrls: string[] = Object.values(files);
