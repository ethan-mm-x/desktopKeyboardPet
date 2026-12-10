<script setup lang="ts">
import { computed, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { PetSnapshot } from "../types";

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
    >
      <div class="pet" :class="[pet.anim, pet.mood]">
        <div class="ear left" />
        <div class="ear right" />
        <div class="face">
          <div class="eye left" />
          <div class="eye right" />
          <div class="blush left" />
          <div class="blush right" />
          <div class="mouth" />
        </div>
        <div class="body" />
        <div class="shadow" />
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
  top: 46%;
  transform: translate(-50%, -50%);
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
}

.pet {
  width: 120px;
  height: 120px;
  position: relative;
  animation: bob 2.4s ease-in-out infinite;
}

.pet.eat {
  animation: munch 0.45s ease-in-out 3;
}

.pet.poop {
  animation: squat 0.6s ease-in-out 2;
}

.pet.dirty .face,
.pet.dirty .body {
  filter: saturate(0.75) brightness(0.95);
}

.pet.hungry .mouth {
  width: 14px;
  height: 10px;
  border-radius: 50%;
  border: 2px solid #5c4030;
  background: transparent;
  border-top: none;
  transform: translateX(-50%) rotate(180deg);
}

.ear {
  position: absolute;
  top: 8px;
  width: 28px;
  height: 34px;
  background: #ffc2d1;
  border-radius: 60% 60% 40% 40%;
  border: 2px solid #e89aab;
}

.ear.left {
  left: 18px;
  transform: rotate(-18deg);
}

.ear.right {
  right: 18px;
  transform: rotate(18deg);
}

.face {
  position: absolute;
  left: 50%;
  top: 28px;
  transform: translateX(-50%);
  width: 84px;
  height: 72px;
  background: radial-gradient(circle at 50% 40%, #ffe8ef, #ffc2d1);
  border-radius: 50%;
  border: 2px solid #e89aab;
  z-index: 2;
}

.eye {
  position: absolute;
  top: 28px;
  width: 8px;
  height: 10px;
  background: #4a3428;
  border-radius: 50%;
  animation: blink 4.5s infinite;
}

.eye.left {
  left: 22px;
}

.eye.right {
  right: 22px;
}

.blush {
  position: absolute;
  top: 40px;
  width: 12px;
  height: 7px;
  background: rgba(255, 120, 140, 0.45);
  border-radius: 50%;
}

.blush.left {
  left: 12px;
}

.blush.right {
  right: 12px;
}

.mouth {
  position: absolute;
  left: 50%;
  bottom: 16px;
  width: 12px;
  height: 6px;
  border: 2px solid #5c4030;
  border-top: none;
  border-radius: 0 0 12px 12px;
  transform: translateX(-50%);
  background: transparent;
}

.body {
  position: absolute;
  left: 50%;
  bottom: 8px;
  transform: translateX(-50%);
  width: 70px;
  height: 42px;
  background: #ffc2d1;
  border-radius: 40% 40% 45% 45%;
  border: 2px solid #e89aab;
}

.shadow {
  position: absolute;
  left: 50%;
  bottom: 0;
  width: 70px;
  height: 12px;
  transform: translateX(-50%);
  background: rgba(80, 50, 40, 0.18);
  border-radius: 50%;
  filter: blur(1px);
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

@keyframes bob {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-6px);
  }
}

@keyframes blink {
  0%,
  92%,
  100% {
    transform: scaleY(1);
  }
  96% {
    transform: scaleY(0.1);
  }
}

@keyframes munch {
  0%,
  100% {
    transform: translateY(0) scale(1);
  }
  50% {
    transform: translateY(4px) scale(1.04);
  }
}

@keyframes squat {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(8px) scale(1.02, 0.94);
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
