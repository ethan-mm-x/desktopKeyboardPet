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
  cleanPoop: [poopId: string];
}>();

const moodLabel = computed(() => {
  switch (props.pet.mood) {
    case "dirty":
      return "有点脏…";
    case "hungry":
      return "饿饿的";
    case "sleepy":
      return "想吃点心";
    default:
      return "开开心心";
  }
});

const foodPct = computed(() =>
  Math.round((props.pet.food / Math.max(props.pet.foodCapacity, 1)) * 100),
);

const pointerOrigin = ref<{ x: number; y: number } | null>(null);
const didDrag = ref(false);

const mode = ref<AnimMode>("idle");
const frameIdx = ref(0);
const hovering = ref(false);

let tickTimer: ReturnType<typeof setInterval> | null = null;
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
  if (tickTimer) clearInterval(tickTimer);
  mode.value = "rise";
  frameIdx.value = 0;
  tickTimer = setInterval(() => {
    if (frameIdx.value >= RISE_FRAMES.length - 1) {
      startIdleLoop();
      scheduleRise();
      return;
    }
    frameIdx.value += 1;
  }, 280);
}

function scheduleRise() {
  if (riseWaitTimer) clearTimeout(riseWaitTimer);
  const wait = 9000 + Math.random() * 7000;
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
  const target = e.target as HTMLElement;
  if (target.closest(".no-drag")) return;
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
    <div class="hud">
      <div class="food-bar" title="粮仓">
        <div class="food-fill" :style="{ width: foodPct + '%' }" />
        <span class="food-text">粮 {{ pet.food }}/{{ pet.foodCapacity }}</span>
      </div>
      <div class="daily">今日 +{{ pet.foodEarnedToday }}/{{ pet.dailyFoodCap }}</div>
    </div>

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
    </div>

    <p class="mood">{{ moodLabel }}</p>
    <p class="hint">拖拽移动 · 点宠物练打字 · 点粑粑清理</p>

    <div class="poops">
      <button
        v-for="(poop, i) in pet.poops"
        :key="poop.id"
        class="poop no-drag"
        type="button"
        :style="{ left: 28 + i * 52 + 'px' }"
        @click.stop="emit('cleanPoop', poop.id)"
        :aria-label="'清理粑粑'"
      >
        <span class="poop-blob" />
      </button>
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

.hud {
  position: absolute;
  top: 8px;
  left: 10px;
  right: 10px;
  z-index: 5;
  pointer-events: none;
}

.food-bar {
  position: relative;
  height: 16px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid rgba(120, 90, 60, 0.25);
  overflow: hidden;
}

.food-fill {
  height: 100%;
  background: linear-gradient(90deg, #f6b26b, #f4a261);
  transition: width 0.3s ease;
}

.food-text {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  font-size: 10px;
  color: #5c4030;
  font-weight: 700;
}

.daily {
  margin-top: 4px;
  font-size: 10px;
  color: #6b4f3a;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.6);
}

.pet-hit {
  position: absolute;
  left: 50%;
  top: 48%;
  transform: translate(-50%, -50%);
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
}

.pet {
  width: 152px;
  height: 132px;
  position: relative;
  display: grid;
  place-items: end center;
  transform-origin: 50% 90%;
}

.capy-frame {
  width: 152px;
  height: 152px;
  object-fit: contain;
  image-rendering: auto;
  pointer-events: none;
  user-select: none;
  -webkit-user-drag: none;
}

.pet.eat {
  animation: munch 0.45s ease-in-out 3;
}

.pet.poop {
  animation: squat 0.6s ease-in-out 2;
}

.pet.dirty .capy-frame {
  filter: saturate(0.72) brightness(0.94);
}

.pet.hungry .capy-frame {
  filter: saturate(1.05) brightness(1.02);
}

.pet.sleepy .capy-frame {
  filter: brightness(0.96);
}

.mood {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 42px;
  text-align: center;
  margin: 0;
  font-size: 12px;
  color: #5c4030;
  font-weight: 700;
  pointer-events: none;
}

.hint {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 18px;
  text-align: center;
  margin: 0;
  font-size: 10px;
  color: rgba(92, 64, 48, 0.75);
  pointer-events: none;
}

.poops {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 56px;
  height: 36px;
  pointer-events: none;
}

.poop {
  position: absolute;
  bottom: 0;
  width: 34px;
  height: 34px;
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
  pointer-events: auto;
}

.poop-blob {
  display: block;
  width: 26px;
  height: 22px;
  margin: 6px auto 0;
  background: radial-gradient(circle at 40% 30%, #c48a5a, #8b5a2b);
  border-radius: 50% 50% 45% 45%;
  box-shadow: 0 2px 0 rgba(0, 0, 0, 0.15);
  animation: wiggle 1.8s ease-in-out infinite;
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

@keyframes squat {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(6px) scale(1.02, 0.94);
  }
}

@keyframes wiggle {
  0%,
  100% {
    transform: rotate(-4deg);
  }
  50% {
    transform: rotate(4deg);
  }
}
</style>
