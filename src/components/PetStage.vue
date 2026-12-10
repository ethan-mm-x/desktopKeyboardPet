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
import blink3 from "../assets/pet/blink/blink-3.png";
import blink4 from "../assets/pet/blink/blink-4.png";

const IDLE_FRAMES = [idle1, idle2, idle3, idle4];
const RISE_FRAMES = [rise1, rise2, rise3, rise4];
const BLINK_FRAMES = [blink1, blink2, blink3, blink4];

type AnimMode = "idle" | "rise" | "blink";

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
const hovering = ref(false);

let tickTimer: ReturnType<typeof setInterval> | null = null;
let riseStepTimer: ReturnType<typeof setTimeout> | null = null;
let riseWaitTimer: ReturnType<typeof setTimeout> | null = null;

const frameSrc = computed(() => {
  const frames =
    mode.value === "rise"
      ? RISE_FRAMES
      : mode.value === "blink"
        ? BLINK_FRAMES
        : IDLE_FRAMES;
  return frames[frameIdx.value % frames.length];
});

function clearTimers() {
  if (tickTimer) {
    clearInterval(tickTimer);
    tickTimer = null;
  }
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
  if (tickTimer) clearInterval(tickTimer);
  mode.value = hovering.value ? "blink" : "idle";
  frameIdx.value = 0;
  tickTimer = setInterval(() => {
    if (mode.value === "rise") return;
    const len = mode.value === "blink" ? BLINK_FRAMES.length : IDLE_FRAMES.length;
    frameIdx.value = (frameIdx.value + 1) % len;
  }, mode.value === "blink" ? 220 : 420);
}

function playRiseOnce() {
  if (hovering.value) {
    scheduleRise();
    return;
  }
  if (tickTimer) {
    clearInterval(tickTimer);
    tickTimer = null;
  }
  if (riseStepTimer) {
    clearTimeout(riseStepTimer);
    riseStepTimer = null;
  }
  mode.value = "rise";
  // rise frames: 0 lie → 1 lift → 2 stand → 3 settle/lie
  frameIdx.value = 0;

  const standHoldMs = 4500 + Math.random() * 2500; // stay up ~4.5–7s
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
        startIdleLoop();
        scheduleRise();
      }
    }, delay);
  };

  runStep(1, stepMs);
}

function scheduleRise() {
  if (riseWaitTimer) clearTimeout(riseWaitTimer);
  // shorter lie time between stands: ~3.5–6.5s
  const wait = 3500 + Math.random() * 3000;
  riseWaitTimer = setTimeout(() => {
    playRiseOnce();
  }, wait);
}

function onPetEnter() {
  hovering.value = true;
  if (mode.value === "rise") return;
  mode.value = "blink";
  frameIdx.value = 0;
  if (tickTimer) clearInterval(tickTimer);
  tickTimer = setInterval(() => {
    frameIdx.value = (frameIdx.value + 1) % BLINK_FRAMES.length;
  }, 220);
}

function onPetLeave() {
  hovering.value = false;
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
      @pointerenter="onPetEnter"
      @pointerleave="onPetLeave"
    >
      <div class="pet" :class="[pet.anim, pet.mood]">
        <img class="capy-frame" :src="frameSrc" alt="" draggable="false" />
      </div>

      <!-- grass stack: in front of face (right side when facing right) -->
      <div class="grass-stack" aria-hidden="true">
        <svg
          v-for="n in grassCount"
          :key="n"
          class="grass"
          :style="{ bottom: (n - 1) * 14 + 'px' }"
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
  left: 50%;
  top: 52%;
  transform: translate(-50%, -50%);
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
  width: 200px;
  height: 150px;
}

.grass-stack {
  position: absolute;
  right: 6px;
  bottom: 18px;
  width: 32px;
  height: 120px;
  z-index: 3;
  pointer-events: none;
}

.grass {
  position: absolute;
  right: 0;
  width: 28px;
  height: 34px;
  overflow: visible;
  animation: grass-sway 2.4s ease-in-out infinite;
  transform-origin: 50% 100%;
}

.grass:nth-child(2n) {
  animation-duration: 2.8s;
  animation-delay: 0.2s;
  right: 4px;
}

.grass:nth-child(3n) {
  animation-duration: 2.1s;
  animation-delay: 0.35s;
  right: -2px;
}

.pet {
  position: absolute;
  left: 4px;
  bottom: 0;
  width: 152px;
  height: 132px;
  display: grid;
  place-items: end center;
  transform-origin: 50% 90%;
  z-index: 1;
}

.capy-frame {
  width: 152px;
  height: 152px;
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
