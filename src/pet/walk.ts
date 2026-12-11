import { ref } from "vue";
import {
  LogicalPosition,
  currentMonitor,
  getCurrentWindow,
  monitorFromPoint,
} from "@tauri-apps/api/window";

const HOME_KEY = "pet-home";
// ~10px per walk frame (pet.json walk.ms = 170) so feet don't slide
const SPEED = 60; // logical px per second
const MOVE_SETTLE_MS = 400;

type Dir = -1 | 1;

interface Home {
  x: number;
  y: number;
}

function loadHome(): Home | null {
  try {
    const h = JSON.parse(localStorage.getItem(HOME_KEY) ?? "null");
    return typeof h?.x === "number" && typeof h?.y === "number" ? h : null;
  } catch {
    return null;
  }
}

function saveHome(h: Home) {
  localStorage.setItem(HOME_KEY, JSON.stringify(h));
}

async function windowPos(): Promise<Home> {
  const win = getCurrentWindow();
  const scale = await win.scaleFactor();
  const p = await win.outerPosition();
  return { x: p.x / scale, y: p.y / scale };
}

/** Logical [minX, maxX] the window's left edge may occupy on its monitor. */
async function xBounds(): Promise<[number, number] | null> {
  const win = getCurrentWindow();
  const mon = await currentMonitor();
  if (!mon) return null;
  const s = mon.scaleFactor;
  const width = (await win.outerSize()).width / s;
  const left = mon.position.x / s;
  return [left, left + mon.size.width / s - width];
}

const rand = (lo: number, hi: number) => lo + Math.random() * (hi - lo);
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/**
 * Idle wandering around a "home" spot. Home = where the user last dropped the
 * window; walks go 40-80px left or right, pause, then come back.
 */
export function useWalk(blocker: () => string | null) {
  const canWalk = () => blocker() === null;
  const walking = ref<Dir | null>(null);
  let home = loadHome();
  let selfMoving = false;
  let stopped = false;
  let nextTimer: ReturnType<typeof setTimeout> | null = null;
  let settleTimer: ReturnType<typeof setTimeout> | null = null;
  let unlistenMoved: (() => void) | null = null;

  async function glide(fromX: number, toX: number, y: number): Promise<boolean> {
    const dist = Math.abs(toX - fromX);
    if (dist < 1) return true;
    walking.value = toX < fromX ? -1 : 1;
    const ms = (dist / SPEED) * 1000;
    const start = performance.now();
    const win = getCurrentWindow();
    try {
      for (;;) {
        if (stopped || !canWalk()) return false;
        const t = Math.min(1, (performance.now() - start) / ms);
        await win.setPosition(new LogicalPosition(fromX + (toX - fromX) * t, y));
        if (t >= 1) return true;
        await new Promise(requestAnimationFrame);
      }
    } finally {
      walking.value = null;
    }
  }

  async function stroll() {
    if (stopped) return;
    if (!canWalk()) return schedule(5000);
    selfMoving = true;
    try {
      const pos = await windowPos();
      home ??= pos;
      const bounds = await xBounds();
      const clamp = (x: number) => (bounds ? Math.min(bounds[1], Math.max(bounds[0], x)) : x);
      const awayX = clamp(home.x + (Math.random() < 0.5 ? -1 : 1) * rand(50, 110));
      // already off home (an interrupted walk): just head back
      const needsOut = Math.abs(pos.x - home.x) < 1;
      if (needsOut) {
        if (!(await glide(pos.x, awayX, pos.y))) return;
        await sleep(rand(1200, 2500));
      }
      const from = needsOut ? awayX : pos.x;
      await glide(from, home.x, pos.y);
    } finally {
      // let the trailing onMoved events pass before treating moves as drags
      setTimeout(() => (selfMoving = false), MOVE_SETTLE_MS);
      schedule();
    }
  }

  function schedule(ms = rand(12_000, 30_000)) {
    if (nextTimer) clearTimeout(nextTimer);
    if (!stopped) nextTimer = setTimeout(stroll, ms);
  }

  async function restoreHome() {
    if (!home) return;
    const scale = await getCurrentWindow().scaleFactor();
    if (!(await monitorFromPoint(home.x * scale, home.y * scale))) return;
    selfMoving = true;
    await getCurrentWindow().setPosition(new LogicalPosition(home.x, home.y));
    setTimeout(() => (selfMoving = false), MOVE_SETTLE_MS);
  }

  async function start() {
    stopped = false;
    await restoreHome().catch(() => undefined);
    unlistenMoved = await getCurrentWindow()
      .onMoved(() => {
        if (selfMoving) return;
        if (settleTimer) clearTimeout(settleTimer);
        settleTimer = setTimeout(async () => {
          home = await windowPos();
          saveHome(home);
        }, MOVE_SETTLE_MS);
      })
      .catch(() => null);
    schedule(5000);
  }

  function stop() {
    stopped = true;
    if (nextTimer) clearTimeout(nextTimer);
    if (settleTimer) clearTimeout(settleTimer);
    unlistenMoved?.();
  }

  return { walking, start, stop };
}
