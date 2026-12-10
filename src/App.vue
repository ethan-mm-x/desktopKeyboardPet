<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import PetStage from "./components/PetStage.vue";
import PracticePanel from "./components/PracticePanel.vue";
import type {
  KeyResult,
  PetSnapshot,
  PracticeBank,
  PracticeStart,
  TypingView,
} from "./types";

const role = ref<"pet" | "practice">("pet");
const pet = ref<PetSnapshot | null>(null);
const session = ref<TypingView | null>(null);
const toast = ref<string | null>(null);
const error = ref<string | null>(null);

let tickTimer: number | null = null;
const unlistens: UnlistenFn[] = [];

async function refreshPet() {
  pet.value = await invoke<PetSnapshot>("get_pet_state");
}

async function refreshSession() {
  const current = await invoke<TypingView | null>("get_session");
  session.value = current;
  pet.value = await invoke<PetSnapshot>("get_pet_state");
}

async function tick() {
  if (role.value !== "pet") return;
  pet.value = await invoke<PetSnapshot>("tick_pet");
}

let openingFeed = false;

async function openFeed() {
  if (openingFeed) return;
  openingFeed = true;
  error.value = null;
  toast.value = null;
  try {
    await invoke<PracticeStart>("enter_feed_practice");
    await refreshPet();
  } catch (e) {
    error.value = String(e);
  } finally {
    openingFeed = false;
  }
}

let advancing = false;
let advanceTimer: number | null = null;

function isContinuable(mode: string | undefined) {
  return mode === "feed" || mode === "tricky" || mode === "words";
}

async function advanceSegment() {
  if (advancing) return;
  advancing = true;
  try {
    const next = await invoke<PracticeStart>("next_feed_segment");
    pet.value = next.pet;
    session.value = next.session;
  } finally {
    advancing = false;
  }
}

function scheduleNextSegment() {
  if (advanceTimer) window.clearTimeout(advanceTimer);
  advanceTimer = window.setTimeout(() => {
    advanceTimer = null;
    if (session.value?.finished && isContinuable(session.value.mode)) {
      void advanceSegment();
    }
  }, 450);
}

async function switchBank(bank: PracticeBank) {
  if (advancing) return;
  if (advanceTimer) {
    window.clearTimeout(advanceTimer);
    advanceTimer = null;
  }
  toast.value = null;
  const res = await invoke<PracticeStart>("switch_practice_bank", { bank });
  pet.value = res.pet;
  session.value = res.session;
}

async function onKey(key: string) {
  if (!session.value || advancing) return;

  if (session.value.finished) {
    if (isContinuable(session.value.mode)) {
      if (advanceTimer) {
        window.clearTimeout(advanceTimer);
        advanceTimer = null;
      }
      await advanceSegment();
      toast.value = null;
    } else {
      return;
    }
  }

  const res = await invoke<KeyResult>("typing_key", { key });
  session.value = res.session;
  pet.value = res.pet;
  if (res.granted > 0) {
    toast.value = `长出小草 +${res.granted}`;
  } else if (res.session.finished && res.grantReason === "accuracy_below_threshold") {
    toast.value = "正确率不够，自动下一段";
  } else if (res.session.finished && res.grantReason === "progress") {
    toast.value = `再打一会儿就长草（${pet.value?.wordsProgress ?? 0}/${pet.value?.wordsPerGrass ?? 10}）`;
  } else if (res.session.finished && res.grantReason === "capacity") {
    toast.value = "小草已经叠满啦，继续练习";
  }

  if (res.session.finished && isContinuable(res.session.mode)) {
    scheduleNextSegment();
  }
}

async function exitPractice() {
  pet.value = await invoke<PetSnapshot>("exit_practice");
  session.value = null;
  toast.value = null;
}

onMounted(async () => {
  try {
    const label = getCurrentWindow().label;
    role.value = label === "practice" ? "practice" : "pet";

    if (role.value === "pet") {
      await refreshPet();
      tickTimer = window.setInterval(() => {
        void tick();
      }, 5000);
      unlistens.push(
        await listen<PetSnapshot>("pet-updated", (e) => {
          pet.value = e.payload;
        }),
      );
    } else {
      await refreshSession();
      unlistens.push(
        await listen<PracticeStart>("practice-started", (e) => {
          session.value = e.payload.session;
          pet.value = e.payload.pet;
          toast.value = null;
        }),
      );
      unlistens.push(
        await listen("practice-ready", () => {
          void refreshSession();
        }),
      );
      unlistens.push(
        await listen<PetSnapshot>("pet-updated", (e) => {
          pet.value = e.payload;
        }),
      );
      unlistens.push(
        await listen("practice-closed", () => {
          session.value = null;
          toast.value = null;
        }),
      );
    }
  } catch (e) {
    error.value = String(e);
  }
});

onUnmounted(() => {
  if (tickTimer) window.clearInterval(tickTimer);
  if (advanceTimer) window.clearTimeout(advanceTimer);
  unlistens.forEach((u) => u());
});
</script>

<template>
  <div class="app" :class="role">
    <p v-if="error" class="error">{{ error }}</p>

    <PetStage
      v-if="role === 'pet' && pet"
      :pet="pet"
      @open-feed="openFeed"
    />

    <PracticePanel
      v-else-if="role === 'practice' && session && pet"
      :session="session"
      :pet="pet"
      :toast="toast"
      @key="onKey"
      @exit="exitPractice"
      @switch-bank="switchBank"
    />

    <div v-else-if="role === 'practice'" class="loading practice-wait">
      等待开始练习…
      <p class="hint">点桌宠或粑粑即可打开本题</p>
    </div>

    <div v-else class="loading">加载中…</div>
  </div>
</template>

<style>
html,
body,
#app {
  margin: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: transparent;
}

.app {
  width: 100%;
  height: 100%;
}

.app.practice {
  background: #fffaf4;
  overflow: auto;
}

.app.pet {
  background: transparent;
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none;
  -webkit-touch-callout: none;
}

.app.pet * {
  user-select: none !important;
  -webkit-user-select: none !important;
}

.loading,
.error {
  margin: 0;
  padding: 16px;
  font-family: "Nunito", "PingFang SC", sans-serif;
  color: #5c4030;
}

.practice-wait {
  display: grid;
  place-content: center;
  height: 100%;
  text-align: center;
  gap: 8px;
}

.practice-wait .hint {
  margin: 0;
  opacity: 0.7;
  font-size: 13px;
}

.error {
  color: #c1121f;
}
</style>
