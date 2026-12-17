<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { PetSnapshot } from "../types";
import {
  allFrameUrls,
  frameMs,
  framesOf,
  oneShotMs,
  type StateName,
} from "../pet/sprites";
import { cursor, startCursorPoll, stopCursorPoll, type Point } from "../pet/cursor";
import { opaqueAt, preloadMasks } from "../pet/hitMask";
import { usePetHome } from "../pet/walk";

const props = defineProps<{
  pet: PetSnapshot;
}>();

const emit = defineEmits<{
  openFeed: [];
}>();

const practicing = computed(() => Boolean(props.pet.practicing));

const pointerOrigin = ref<Point | null>(null);
const didDrag = ref(false);
const lastOpenAt = ref(0);
const hovering = ref(false);
const oneShot = ref<StateName | null>(null);

const spriteEl = ref<HTMLElement | null>(null);

const { start: startHome, stop: stopHome } = usePetHome();

const state = computed<StateName>(() => {
  if (oneShot.value) return oneShot.value;
  if (practicing.value) return "stand";
  if (hovering.value) return "hover";
  if (props.pet.mood === "sleepy") return "sleepy";
  return "lie";
});

const frames = computed(() => framesOf(state.value));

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
  () => props.pet.cheer,
  (now, before) => {
    if (now > before) play("happy");
  },
);

watch(
  () => props.pet.sigh,
  (now, before) => {
    if (now > before) play("sad");
  },
);

watch(
  () => props.pet.mood,
  (now, before) => {
    if (now === "sleepy" && before !== "sleepy") play("yawn");
  },
);

watch(hovering, (now) => {
  if (!now || practicing.value || oneShot.value) return;
  const r = Math.random();
  if (r < 1 / 3) play("cute");
  else if (r < 2 / 3) play("confused");
  else play("wink");
});

watch(practicing, (now) => {
  if (now) hovering.value = false;
});

// --- hit test / click-through ---------------------------------------------

function spriteUV(c: Point): [number, number] | null {
  const r = spriteEl.value?.getBoundingClientRect();
  if (!r || !r.width) return null;
  return [(c.x - r.left) / r.width, (c.y - r.top) / r.height];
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
  setPassthrough(!onPet);
});

// --- pointer ------------------------------------------------------------------

function openFeedOnce() {
  const now = Date.now();
  if (now - lastOpenAt.value < 600) return;
  lastOpenAt.value = now;
  emit("openFeed");
}

onMounted(() => {
  scheduleFrame();
  void preloadMasks(allFrameUrls);
  startCursorPoll();
  void startHome();
});

onUnmounted(() => {
  if (frameTimer) clearTimeout(frameTimer);
  if (oneShotTimer) clearTimeout(oneShotTimer);
  stopCursorPoll();
  stopHome();
  setPassthrough(false);
});

function clearDomSelection() {
  const sel = window.getSelection?.();
  if (sel && sel.rangeCount > 0) sel.removeAllRanges();
}

async function onStagePointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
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
        aria-label="打开打字练习"
        :class="[pet.mood, { practicing }]"
        @keydown="onPetKey"
      >
        <div ref="spriteEl" class="sprite" :class="`state-${state}`">
          <img class="pet-frame" :src="frameSrc" alt="" draggable="false" />
        </div>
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

.pet {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  top: 0;
  display: grid;
  place-items: end center;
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
  width: 104px;
  height: 132px;
  pointer-events: none;
}

.pet-frame {
  width: 104px;
  height: 132px;
  object-fit: contain;
  image-rendering: auto;
  pointer-events: none;
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none;
  -webkit-touch-callout: none;
  outline: none;
}

.pet.sleepy .pet-frame {
  filter: brightness(0.97);
}
</style>
