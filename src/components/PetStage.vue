<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { PetSnapshot } from "../types";
import {
  SPRITE_SIZE,
  allFrameUrls,
  eyes,
  frameMs,
  framesOf,
  oneShotMs,
  type StateName,
} from "../pet/sprites";
import { cursor, startCursorPoll, stopCursorPoll, type Point } from "../pet/cursor";
import { opaqueAt, preloadMasks } from "../pet/hitMask";
import { useWalk } from "../pet/walk";

const props = defineProps<{
  pet: PetSnapshot;
}>();

const emit = defineEmits<{
  openFeed: [];
}>();

const grassCount = computed(() =>
  Math.max(0, Math.min(props.pet.food, props.pet.foodCapacity || 12)),
);

const practicing = computed(() => Boolean(props.pet.practicing));

const pointerOrigin = ref<Point | null>(null);
const didDrag = ref(false);
const lastOpenAt = ref(0);
const hovering = ref(false);
const oneShot = ref<StateName | null>(null);

const spriteEl = ref<HTMLElement | null>(null);
const grassEl = ref<HTMLElement | null>(null);

function walkBlocker(): string | null {
  if (practicing.value) return "practicing";
  if (hovering.value) return "hovering";
  if (oneShot.value) return `oneShot:${oneShot.value}`;
  if (pointerOrigin.value) return "pointerDown";
  if (props.pet.anim === "eat") return "eating";
  return null;
}

const { walking, start: startWalk, stop: stopWalk } = useWalk(walkBlocker);

const state = computed<StateName>(() => {
  if (walking.value) return "walk";
  if (oneShot.value) return oneShot.value;
  if (practicing.value) return "stand";
  if (props.pet.anim === "eat") return "eat";
  if (hovering.value) return "hover";
  if (props.pet.mood === "sleepy") return "sleepy";
  return "lie";
});

// art faces left; flip so the pet faces right unless walking left
const flipped = computed(() => walking.value !== -1);

const tracking = computed(() => state.value === eyes.state && cursor.value !== null);

const frames = computed(() => (tracking.value ? eyes.frames : framesOf(state.value)));

const frameIdx = ref(0);
const frameSrc = computed(() => frames.value[frameIdx.value % frames.value.length]);

let frameTimer: ReturnType<typeof setTimeout> | null = null;
let oneShotTimer: ReturnType<typeof setTimeout> | null = null;

function scheduleFrame() {
  if (frameTimer) clearTimeout(frameTimer);
  frameTimer = setTimeout(() => {
    frameIdx.value = (frameIdx.value + 1) % frames.value.length;
    scheduleFrame();
  }, frameMs(state.value, frameIdx.value));
}

watch(state, () => {
  frameIdx.value = 0;
  scheduleFrame();
});

function play(s: StateName) {
  oneShot.value = s;
  if (oneShotTimer) clearTimeout(oneShotTimer);
  oneShotTimer = setTimeout(() => (oneShot.value = null), oneShotMs(s));
}

watch(
  () => props.pet.food,
  (now, before) => {
    if (now > before) play("happy");
  },
);

watch(hovering, (now) => {
  if (!now || practicing.value || oneShot.value) return;
  if (props.pet.mood === "hungry") play("shake");
  else if (Math.random() < 0.35) play("cute");
});

watch(practicing, (now) => {
  if (now) hovering.value = false;
});

// --- hit test / click-through ---------------------------------------------

function spriteUV(c: Point): [number, number] | null {
  const r = spriteEl.value?.getBoundingClientRect();
  if (!r || !r.width) return null;
  const u = (c.x - r.left) / r.width;
  return [flipped.value ? 1 - u : u, (c.y - r.top) / r.height];
}

function overGrass(c: Point): boolean {
  return Array.from(grassEl.value?.querySelectorAll("svg") ?? []).some((el) => {
    const r = el.getBoundingClientRect();
    return c.x >= r.left && c.x <= r.right && c.y >= r.top && c.y <= r.bottom;
  });
}

let passthrough = false;

function setPassthrough(on: boolean) {
  if (on === passthrough) return;
  passthrough = on;
  getCurrentWindow()
    .setIgnoreCursorEvents(on)
    .catch(() => undefined);
}

watch(cursor, (c) => {
  if (!c) return setPassthrough(false);
  if (pointerOrigin.value) return;
  const uv = spriteUV(c);
  const onPet = uv !== null && opaqueAt(frameSrc.value, uv[0], uv[1]);
  hovering.value = onPet && !practicing.value;
  setPassthrough(!onPet && !overGrass(c));
});

// --- eye tracking ------------------------------------------------------------

const pupilStyle = computed(() => {
  const c = cursor.value;
  const r = spriteEl.value?.getBoundingClientRect();
  if (!tracking.value || !c || !r) return null;
  const s = r.width / SPRITE_SIZE;
  const [ax0, ay] = eyes.anchors[frameIdx.value % eyes.anchors.length];
  const ax = flipped.value ? SPRITE_SIZE - ax0 : ax0;
  const dx = c.x - (r.left + ax * s);
  const dy = c.y - (r.top + ay * s);
  const len = Math.hypot(dx, dy) || 1;
  const reach = Math.min(1, len / 60);
  const [mx, my] = eyes.maxOffset;
  const [w, h] = eyes.size;
  const left = (ax + (dx / len) * mx * reach - w / 2) * s;
  const top = (ay + (dy / len) * my * reach - h / 2) * s;
  return {
    width: `${w * s}px`,
    height: `${h * s}px`,
    transform: `translate(${left}px, ${top}px)`,
  };
});

// --- pointer ------------------------------------------------------------------

function openFeedOnce() {
  const now = Date.now();
  // ignore double-click / rapid re-entry that used to jam rise state
  if (now - lastOpenAt.value < 600) return;
  lastOpenAt.value = now;
  emit("openFeed");
}

onMounted(() => {
  scheduleFrame();
  void preloadMasks(allFrameUrls);
  startCursorPoll();
  void startWalk();
});

onUnmounted(() => {
  if (frameTimer) clearTimeout(frameTimer);
  if (oneShotTimer) clearTimeout(oneShotTimer);
  stopCursorPoll();
  stopWalk();
  setPassthrough(false);
});

function clearDomSelection() {
  const sel = window.getSelection?.();
  if (sel && sel.rangeCount > 0) sel.removeAllRanges();
}

async function onStagePointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
  // stop WKWebView image/text selection highlight on click / double-click
  e.preventDefault();
  clearDomSelection();
  pointerOrigin.value = { x: e.clientX, y: e.clientY };
  didDrag.value = false;
}

function onStageDblClick(e: MouseEvent) {
  e.preventDefault();
  clearDomSelection();
}

async function onStagePointerMove(e: PointerEvent) {
  if (!pointerOrigin.value || didDrag.value) return;
  const dist = Math.hypot(
    e.clientX - pointerOrigin.value.x,
    e.clientY - pointerOrigin.value.y,
  );
  if (dist > 6) {
    didDrag.value = true;
    try {
      await getCurrentWindow().startDragging();
    } catch {
      // ignore when not in tauri runtime
    }
    // the native drag swallows pointerup on macOS
    pointerOrigin.value = null;
  }
}

function onStagePointerUp(e: PointerEvent) {
  const target = e.target as HTMLElement;
  const onPet = Boolean(target.closest(".pet"));
  if (pointerOrigin.value && !didDrag.value && onPet) {
    openFeedOnce();
  }
  pointerOrigin.value = null;
  didDrag.value = false;
}

function onPetKey(e: KeyboardEvent) {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    openFeedOnce();
  }
}
</script>

<template>
  <div
    class="stage"
    @pointerdown="onStagePointerDown"
    @pointermove="onStagePointerMove"
    @pointerup="onStagePointerUp"
    @pointercancel="onStagePointerUp"
    @dblclick="onStageDblClick"
    @selectstart.prevent
    @dragstart.prevent
  >
    <div class="pet-hit" role="presentation">
      <div
        class="pet"
        role="button"
        tabindex="0"
        aria-label="打开打字屯粮"
        :class="[pet.anim, pet.mood, { practicing }]"
        @keydown="onPetKey"
      >
        <div
          ref="spriteEl"
          class="sprite"
          :class="`state-${state}`"
          :style="{ '--flip': flipped ? -1 : 1 }"
        >
          <img class="capy-frame" :src="frameSrc" alt="" draggable="false" />
          <span v-if="pupilStyle" class="pupil" :style="pupilStyle" />
        </div>
      </div>

      <div ref="grassEl" class="grass-stack" aria-hidden="true">
        <svg
          v-for="n in grassCount"
          :key="n"
          class="grass"
          :style="{ bottom: (n - 1) * 9 + 'px' }"
          viewBox="0 0 28 36"
          xmlns="http://www.w3.org/2000/svg"
        >
          <path
            d="M14 34 C12 24 6 14 4 4"
            fill="none"
            stroke="#4f9a3a"
            stroke-width="3.2"
            stroke-linecap="round"
          />
          <path
            d="M14 34 C14 22 16 12 18 3"
            fill="none"
            stroke="#6bbf4e"
            stroke-width="2.8"
            stroke-linecap="round"
          />
          <path
            d="M14 34 C16 25 22 16 25 8"
            fill="none"
            stroke="#3f8530"
            stroke-width="2.6"
            stroke-linecap="round"
          />
        </svg>
      </div>
    </div>
  </div>
</template>

<style scoped>
.stage {
  width: 100%;
  height: 100%;
  position: relative;
  overflow: hidden;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
  background: transparent;
  font-family: "Nunito", "PingFang SC", "Hiragino Sans GB", sans-serif;
}

.pet-hit {
  position: absolute;
  inset: 4px 2px 2px 2px;
  border: none;
  background: transparent;
  padding: 0;
  pointer-events: none;
}

.grass-stack {
  position: absolute;
  right: 2px;
  bottom: 6px;
  width: 24px;
  height: 100%;
  z-index: 3;
  pointer-events: none;
}

.grass {
  position: absolute;
  right: 0;
  width: 22px;
  height: 26px;
  overflow: visible;
  animation: grass-sway 2.4s ease-in-out infinite;
  transform-origin: 50% 100%;
}

.grass:nth-child(2n) {
  animation-duration: 2.8s;
  animation-delay: 0.2s;
  right: 3px;
}

.grass:nth-child(3n) {
  animation-duration: 2.1s;
  animation-delay: 0.35s;
  right: -1px;
}

.pet {
  position: absolute;
  left: 0;
  right: 20px;
  bottom: 0;
  top: 0;
  display: grid;
  place-items: end center;
  transform-origin: 50% 90%;
  z-index: 1;
  pointer-events: auto;
  cursor: pointer;
  outline: none !important;
  border: none;
  background: transparent;
  user-select: none;
  -webkit-user-select: none;
  -webkit-tap-highlight-color: transparent;
  -webkit-user-drag: none;
}

.pet:focus,
.pet:focus-visible,
.pet:active {
  outline: none !important;
  box-shadow: none !important;
}

.sprite {
  position: relative;
  width: 118px;
  height: 118px;
  pointer-events: none;
}

.capy-frame {
  width: 118px;
  height: 118px;
  object-fit: contain;
  image-rendering: auto;
  pointer-events: none;
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none;
  -webkit-touch-callout: none;
  transform: scaleX(var(--flip));
  transform-origin: 50% 100%;
  outline: none;
}

.pupil {
  position: absolute;
  left: 0;
  top: 0;
  border-radius: 50%;
  background: #4a2416;
  transition: transform 0.12s ease-out;
  pointer-events: none;
}

.pet.eat .capy-frame {
  animation: munch 0.45s ease-in-out 3;
}

.state-happy .capy-frame {
  animation: hop 0.44s ease-in-out infinite;
}

.state-shake .capy-frame {
  animation: head-shake 0.32s ease-in-out infinite;
}

.pet.dirty .capy-frame,
.pet.hungry .capy-frame {
  filter: saturate(0.85) brightness(0.96);
}

.pet.sleepy .capy-frame {
  filter: brightness(0.97);
}

@keyframes grass-sway {
  0%,
  100% {
    transform: rotate(-4deg);
  }
  50% {
    transform: rotate(5deg);
  }
}

@keyframes munch {
  0%,
  100% {
    transform: scaleX(var(--flip)) translateY(0) scale(1);
  }
  50% {
    transform: scaleX(var(--flip)) translateY(3px) scale(1.03);
  }
}

@keyframes hop {
  0%,
  100% {
    transform: scaleX(var(--flip)) translateY(0);
  }
  40% {
    transform: scaleX(var(--flip)) translateY(-8px);
  }
  70% {
    transform: scaleX(var(--flip)) translateY(0) scaleY(0.96);
  }
}

@keyframes head-shake {
  0%,
  100% {
    transform: scaleX(var(--flip)) rotate(0deg);
  }
  25% {
    transform: scaleX(var(--flip)) rotate(-4deg);
  }
  75% {
    transform: scaleX(var(--flip)) rotate(4deg);
  }
}
</style>
