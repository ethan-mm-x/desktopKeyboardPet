<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { PetSnapshot } from "../types";

import idle1 from "../assets/pet/idle/idle-1.png";
import idle2 from "../assets/pet/idle/idle-2.png";
import idle3 from "../assets/pet/idle/idle-3.png";
import idle4 from "../assets/pet/idle/idle-4.png";
import rise1 from "../assets/pet/rise/rise-1.png";
import rise2 from "../assets/pet/rise/rise-2.png";
import rise3 from "../assets/pet/rise/rise-3.png";
import rise4 from "../assets/pet/rise/rise-4.png";
import blink1 from "../assets/pet/blink/blink-1.png";
import blink2 from "../assets/pet/blink/blink-2.png";

// idle: closed-eye lie only (slow breath). blink open eyes only while hovering.
const IDLE_FRAMES = [idle1, idle2, idle3, idle4];
const RISE_FRAMES = [rise1, rise2, rise3, rise4];
const EYE_CLOSED = blink2; // same as idle closed
const EYE_OPEN = blink1;

type AnimMode = "idle" | "rise" | "hover";

const props = defineProps<{
  pet: PetSnapshot;
}>();

const emit = defineEmits<{
  openFeed: [];
}>();

const grassCount = computed(() =>
  Math.max(0, Math.min(props.pet.food, props.pet.foodCapacity || 12)),
);

const pointerOrigin = ref<{ x: number; y: number } | null>(null);
const didDrag = ref(false);

const mode = ref<AnimMode>("idle");
const frameIdx = ref(0);
const hoverFrame = ref(EYE_CLOSED);
const hovering = ref(false);

let idleTimer: ReturnType<typeof setInterval> | null = null;
let riseStepTimer: ReturnType<typeof setTimeout> | null = null;
let riseWaitTimer: ReturnType<typeof setTimeout> | null = null;
let hoverBlinkTimer: ReturnType<typeof setTimeout> | null = null;

const frameSrc = computed(() => {
  if (mode.value === "rise") {
    return RISE_FRAMES[frameIdx.value % RISE_FRAMES.length];
  }
  if (mode.value === "hover") {
    return hoverFrame.value;
  }
  return IDLE_FRAMES[frameIdx.value % IDLE_FRAMES.length];
});

function clearHoverBlink() {
  if (hoverBlinkTimer) {
    clearTimeout(hoverBlinkTimer);
    hoverBlinkTimer = null;
  }
}

function clearTimers() {
  if (idleTimer) {
    clearInterval(idleTimer);
    idleTimer = null;
  }
  clearHoverBlink();
  if (riseStepTimer) {
    clearTimeout(riseStepTimer);
    riseStepTimer = null;
  }
  if (riseWaitTimer) {
    clearTimeout(riseWaitTimer);
    riseWaitTimer = null;
  }
}

function startIdleLoop() {
  if (idleTimer) {
    clearInterval(idleTimer);
    idleTimer = null;
  }
  clearHoverBlink();
  mode.value = "idle";
  frameIdx.value = 0;
  // slow breath among closed-eye frames — never open-eye blink here
  idleTimer = setInterval(() => {
    if (mode.value !== "idle") return;
    frameIdx.value = (frameIdx.value + 1) % IDLE_FRAMES.length;
  }, 700);
}

function scheduleHoverBlink() {
  clearHoverBlink();
  if (!hovering.value || mode.value === "rise") return;
  // hold open eyes, then one quick close, then open again
  hoverFrame.value = EYE_OPEN;
  hoverBlinkTimer = setTimeout(() => {
    if (!hovering.value || mode.value === "rise") return;
    hoverFrame.value = EYE_CLOSED;
    hoverBlinkTimer = setTimeout(() => {
      if (!hovering.value || mode.value === "rise") return;
      hoverFrame.value = EYE_OPEN;
      // next blink after a pause
      hoverBlinkTimer = setTimeout(() => scheduleHoverBlink(), 1800 + Math.random() * 1600);
    }, 140);
  }, 900 + Math.random() * 900);
}

function playRiseOnce() {
  // rising must not be blocked by hover
  if (idleTimer) {
    clearInterval(idleTimer);
    idleTimer = null;
  }
  clearHoverBlink();
  if (riseStepTimer) {
    clearTimeout(riseStepTimer);
    riseStepTimer = null;
  }
  mode.value = "rise";
  // rise frames: 0 lie → 1 lift → 2 stand → 3 settle/lie
  frameIdx.value = 0;

  const standHoldMs = 4500 + Math.random() * 2500;
  const stepMs = 320;

  const runStep = (nextIdx: number, delay: number) => {
    riseStepTimer = setTimeout(() => {
      riseStepTimer = null;
      if (mode.value !== "rise") return;
      frameIdx.value = nextIdx;
      if (nextIdx === 1) {
        runStep(2, stepMs);
      } else if (nextIdx === 2) {
        runStep(3, standHoldMs);
      } else if (nextIdx === 3) {
        if (hovering.value) {
          mode.value = "hover";
          scheduleHoverBlink();
        } else {
          startIdleLoop();
        }
        scheduleRise();
      }
    }, delay);
  };

  runStep(1, stepMs);
}

function scheduleRise() {
  if (riseWaitTimer) clearTimeout(riseWaitTimer);
  const wait = 3500 + Math.random() * 3000;
  riseWaitTimer = setTimeout(() => {
    playRiseOnce();
  }, wait);
}

function onPetEnter() {
  hovering.value = true;
  if (mode.value === "rise") return;
  if (idleTimer) {
    clearInterval(idleTimer);
    idleTimer = null;
  }
  mode.value = "hover";
  scheduleHoverBlink();
}

function onPetLeave() {
  hovering.value = false;
  clearHoverBlink();
  if (mode.value === "rise") return;
  startIdleLoop();
}

onMounted(() => {
  startIdleLoop();
  scheduleRise();
});

onUnmounted(() => {
  clearTimers();
});

async function onStagePointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
  pointerOrigin.value = { x: e.clientX, y: e.clientY };
  didDrag.value = false;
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
  const onPet = Boolean(target.closest(".pet-hit"));
  if (pointerOrigin.value && !didDrag.value && onPet) {
    emit("openFeed");
  }
  pointerOrigin.value = null;
  didDrag.value = false;
}

function onPetKey(e: KeyboardEvent) {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    emit("openFeed");
  }
}
</script>

<template>
  <div
    class="stage"
    @pointerdown="onStagePointerDown"
    @pointermove="onStagePointerMove"
    @pointerup="onStagePointerUp"
  >
    <div
      class="pet-hit"
      role="button"
      tabindex="0"
      aria-label="打开打字屯粮"
      @keydown="onPetKey"
    >
      <div
        class="pet"
        :class="[pet.anim, pet.mood]"
        @pointerenter="onPetEnter"
        @pointerleave="onPetLeave"
      >
        <img class="capy-frame" :src="frameSrc" alt="" draggable="false" />
      </div>

      <!-- grass stack: in front of face (right side when facing right) -->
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
  background: transparent;
  font-family: "Nunito", "PingFang SC", "Hiragino Sans GB", sans-serif;
}

.pet-hit {
  position: absolute;
  inset: 4px 2px 2px 2px;
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
  /* window chrome is pass-through; only .pet receives hover/click */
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
}

.capy-frame {
  width: 118px;
  height: 118px;
  object-fit: contain;
  image-rendering: auto;
  pointer-events: none;
  user-select: none;
  -webkit-user-drag: none;
  /* face right without regenerating sprites */
  transform: scaleX(-1);
}

.pet.eat {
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
    transform: translateY(0) scale(1);
  }
  50% {
    transform: translateY(3px) scale(1.03);
  }
}
</style>
