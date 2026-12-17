import { LogicalPosition, getCurrentWindow, monitorFromPoint } from "@tauri-apps/api/window";

const HOME_KEY = "pet-home";
const MOVE_SETTLE_MS = 400;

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

/** Remember where the user last dropped the pet window. No automatic strolling. */
export function usePetHome() {
  let home = loadHome();
  let selfMoving = false;
  let settleTimer: ReturnType<typeof setTimeout> | null = null;
  let unlistenMoved: (() => void) | null = null;

  async function restoreHome() {
    if (!home) return;
    const scale = await getCurrentWindow().scaleFactor();
    if (!(await monitorFromPoint(home.x * scale, home.y * scale))) return;
    selfMoving = true;
    await getCurrentWindow().setPosition(new LogicalPosition(home.x, home.y));
    setTimeout(() => (selfMoving = false), MOVE_SETTLE_MS);
  }

  async function start() {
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
  }

  function stop() {
    if (settleTimer) clearTimeout(settleTimer);
    unlistenMoved?.();
  }

  return { start, stop };
}
