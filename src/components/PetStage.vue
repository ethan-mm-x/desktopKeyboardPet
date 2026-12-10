<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { PetSnapshot } from "../types";

import idle1 from "../assets/pet/idle/idle-1.png";
import idle2 from "../assets/pet/idle/idle-2.png";
import idle3 from "../assets/pet/idle/idle-3.png";
import idle4 from "../assets/pet/idle/idle-4.png";
import rise2 from "../assets/pet/rise/rise-2.png";
import rise3 from "../assets/pet/rise/rise-3.png";
import blink1 from "../assets/pet/blink/blink-1.png";
import blink2 from "../assets/pet/blink/blink-2.png";

// lie = not typing; stand = practice session open
const LIE_FRAMES = [idle1, idle2, idle3, idle4];
const STAND_FRAMES = [rise2, rise3];
const EYE_CLOSED = blink2;
const EYE_OPEN = blink1;

type Pose = "lie" | "stand" | "hover";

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

const pointerOrigin = ref<{ x: number; y: number } | null>(null);
const didDrag = ref(false);
const lastOpenAt = ref(0);

const pose = ref<Pose>("lie");
const frameIdx = ref(0);
const hoverFrame = ref(EYE_CLOSED);
const hovering = ref(false);

let breathTimer: ReturnType<typeof setInterval> | null = null;
let hoverBlinkTimer: ReturnType<typeof setTimeout> | null = null;

const frameSrc = computed(() => {
  if (practicing.value) {
    return STAND_FRAMES[frameIdx.value % STAND_FRAMES.length];
  }
  if (pose.value === "hover") {
    return hoverFrame.value;
  }
  return LIE_FRAMES[frameIdx.value % LIE_FRAMES.length];
});

function clearHoverBlink() {
  if (hoverBlinkTimer) {
    clearTimeout(hoverBlinkTimer);
    hoverBlinkTimer = null;
  }
}

function clearBreath() {
  if (breathTimer) {
    clearInterval(breathTimer);
    breathTimer = null;
  }
}

function clearTimers() {
  clearBreath();
  clearHoverBlink();
}

function startLieBreath() {
  clearBreath();
  clearHoverBlink();
  pose.value = "lie";
  frameIdx.value = 0;
  breathTimer = setInterval(() => {
    if (practicing.value || pose.value !== "lie") return;
    frameIdx.value = (frameIdx.value + 1) % LIE_FRAMES.length;
  }, 700);
}

function startStandBreath() {
  clearBreath();
  clearHoverBlink();
  pose.value = "stand";
  frameIdx.value = 0;
  breathTimer = setInterval(() => {
    if (!practicing.value) return;
    frameIdx.value = (frameIdx.value + 1) % STAND_FRAMES.length;
  }, 900);
}

function scheduleHoverBlink() {
  clearHoverBlink();
  if (!hovering.value || practicing.value) return;
  hoverFrame.value = EYE_OPEN;
  hoverBlinkTimer = setTimeout(() => {
    if (!hovering.value || practicing.value) return;
    hoverFrame.value = EYE_CLOSED;
    hoverBlinkTimer = setTimeout(() => {
      if (!hovering.value || practicing.value) return;
      hoverFrame.value = EYE_OPEN;
      hoverBlinkTimer = setTimeout(
        () => scheduleHoverBlink(),
        1800 + Math.random() * 1600,
      );
    }, 140);
  }, 900 + Math.random() * 900);
}

function applyPracticePose() {
  if (practicing.value) {
    hovering.value = false;
    startStandBreath();
  } else if (hovering.value) {
    pose.value = "hover";
    clearBreath();
    scheduleHoverBlink();
  } else {
    startLieBreath();
  }
}

watch(practicing, () => {
  applyPracticePose();
});

function onPetEnter() {
  if (practicing.value) return;
  hovering.value = true;
  clearBreath();
  pose.value = "hover";
  scheduleHoverBlink();
}

function onPetLeave() {
  hovering.value = false;
  clearHoverBlink();
  if (practicing.value) return;
  startLieBreath();
}

function openFeedOnce() {
  const now = Date.now();
  // ignore double-click / rapid re-entry that used to jam rise state
  if (now - lastOpenAt.value < 600) return;
  lastOpenAt.value = now;
  emit("openFeed");
}

onMounted(() => {
  applyPracticePose();
});

onUnmounted(() => {
  clearTimers();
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
        @pointerenter="onPetEnter"
        @pointerleave="onPetLeave"
      >
        <img class="capy-frame" :src="frameSrc" alt="" draggable="false" />
      </div>

      <div class="grass-stack" aria-hidden="true">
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
  transform: scaleX(-1);
  outline: none;
}

.pet.eat .capy-frame {
  animation: munch 0.45s ease-in-out 3;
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
    transform: scaleX(-1) translateY(0) scale(1);
  }
  50% {
    transform: scaleX(-1) translateY(3px) scale(1.03);
  }
}
</style>
