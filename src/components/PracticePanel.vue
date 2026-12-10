<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import VirtualKeyboard from "./VirtualKeyboard.vue";
import type { PetSnapshot, PracticeBank, TypingView } from "../types";

const props = defineProps<{
  session: TypingView;
  pet: PetSnapshot;
  toast?: string | null;
}>();

const emit = defineEmits<{
  key: [value: string];
  exit: [];
  switchBank: [bank: PracticeBank];
}>();

const pressedKey = ref<string | null>(null);
let pressTimer: number | null = null;

const accuracyPct = computed(() => Math.round(props.session.accuracy * 100));
const progressPct = computed(() => Math.round(props.session.progress * 100));

/** Typing speed: starts on first key of each segment, updates live while typing. */
const speedStartedAt = ref<number | null>(null);
const speedFrozenMs = ref<number | null>(null);
const nowMs = ref(Date.now());
let speedTick: number | null = null;

function resetSpeed() {
  speedStartedAt.value = null;
  speedFrozenMs.value = null;
  nowMs.value = Date.now();
}

function ensureSpeedStarted() {
  if (speedStartedAt.value == null) {
    speedStartedAt.value = Date.now();
    speedFrozenMs.value = null;
  }
  nowMs.value = Date.now();
}

const elapsedMs = computed(() => {
  if (speedFrozenMs.value != null) return speedFrozenMs.value;
  if (speedStartedAt.value == null) return 0;
  return Math.max(0, nowMs.value - speedStartedAt.value);
});

/** Average seconds per keyed character (incl. wrong). */
const secPerChar = computed(() => {
  const n = props.session.total;
  if (n <= 0 || elapsedMs.value <= 0) return null;
  return elapsedMs.value / n / 1000;
});

/** Correct characters per minute. */
const cpm = computed(() => {
  if (elapsedMs.value <= 0 || props.session.correct <= 0) return null;
  return (props.session.correct * 60000) / elapsedMs.value;
});

const speedLabel = computed(() => {
  if (cpm.value == null) return "—";
  return `${Math.round(cpm.value)} 字/分`;
});

const speedSub = computed(() => {
  if (secPerChar.value == null) return "开打后实时统计";
  const secText =
    secPerChar.value >= 10
      ? secPerChar.value.toFixed(0)
      : secPerChar.value.toFixed(2);
  return `约 ${secText} 秒/字`;
});

// Watch primitives only — array getters recreate refs each run and reset every key.
watch(
  () => props.session.target,
  () => resetSpeed(),
);
watch(
  () => props.session.mode,
  () => resetSpeed(),
);

watch(
  () => props.session.total,
  (total) => {
    if (total > 0) {
      ensureSpeedStarted();
      if (!props.session.finished) {
        speedFrozenMs.value = null;
      }
    }
  },
);

watch(
  () => props.session.finished,
  (done) => {
    if (done && speedStartedAt.value != null) {
      speedFrozenMs.value = Date.now() - speedStartedAt.value;
      nowMs.value = Date.now();
    }
  },
);

const showTabs = computed(
  () => props.session.mode === "feed" || props.session.mode === "tricky",
);

const title = computed(() => {
  switch (props.session.mode) {
    case "tricky":
      return "易错强化";
    case "clean":
      return "打字铲粑粑";
    default:
      return "打字屯粮";
  }
});

const isTricky = computed(() => props.session.mode === "tricky");

const chars = computed(() => {
  if (isTricky.value) return [];
  const target = [...props.session.target];
  const typed = [...props.session.typed];
  return target.map((ch, i) => {
    const t = typed[i];
    let status: "pending" | "correct" | "wrong" | "caret" = "pending";
    if (t !== undefined) {
      status = t === ch ? "correct" : "wrong";
    } else if (i === typed.length) {
      status = "caret";
    }
    return {
      ch: ch === " " ? "\u00A0" : ch,
      raw: ch,
      status,
      isSpace: ch === " ",
    };
  });
});

const trickyBlocks = computed(() => {
  return props.session.segments.map((seg) => {
    if (seg.kind === "literal") {
      return {
        ...seg,
        showPy: false,
        hasError: false,
        pyChars: [] as Array<{ ch: string; status: string; typed?: string }>,
      };
    }
    const py = seg.py ?? "";
    const typed = [...seg.typed];
    const pyChars = [...py].map((ch, i) => {
      const t = typed[i];
      let status = "pending";
      if (t !== undefined) {
        status = t === ch ? "correct" : "wrong";
      } else if (seg.active && i === typed.length) {
        status = "caret";
      }
      return { ch, status, typed: t };
    });
    const hasError = pyChars.some((c) => c.status === "wrong");
    return { ...seg, showPy: Boolean(py), hasError, pyChars };
  });
});

function flash(key: string) {
  pressedKey.value = key === " " ? " " : key;
  if (pressTimer) window.clearTimeout(pressTimer);
  pressTimer = window.setTimeout(() => {
    pressedKey.value = null;
  }, 120);
}

function onKey(key: string) {
  flash(key);
  emit("key", key);
}

const BANK_SHORTCUTS: Record<string, { bank: PracticeBank; mode: string }> = {
  "1": { bank: "daily", mode: "feed" },
  "2": { bank: "tricky", mode: "tricky" },
};

function onWindowKey(e: KeyboardEvent) {
  const target = BANK_SHORTCUTS[e.key];
  if (showTabs.value && target && (e.metaKey || e.ctrlKey) && !e.altKey) {
    e.preventDefault();
    if (props.session.mode !== target.mode) emit("switchBank", target.bank);
    return;
  }
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.isComposing || e.keyCode === 229) return;
  if (e.key === "Escape") {
    emit("exit");
    return;
  }
  if (e.key === "Backspace") {
    e.preventDefault();
    onKey("Backspace");
    return;
  }
  if (e.key.length === 1) {
    e.preventDefault();
    onKey(e.key);
  }
}

onMounted(() => {
  window.addEventListener("keydown", onWindowKey);
  speedTick = window.setInterval(() => {
    if (speedStartedAt.value != null && speedFrozenMs.value == null) {
      nowMs.value = Date.now();
    }
  }, 200);
});
onUnmounted(() => {
  window.removeEventListener("keydown", onWindowKey);
  if (pressTimer) window.clearTimeout(pressTimer);
  if (speedTick) window.clearInterval(speedTick);
});
</script>

<template>
  <div class="panel">
    <header class="top">
      <div>
        <h1>{{ title }}</h1>
        <p class="sub">
          正确率 ≥ {{ Math.round(pet.accuracyThreshold * 100) }}% 才结算
          <span v-if="isTricky"> · 请用英文键盘敲拼音</span>
        </p>
      </div>
      <button class="ghost" type="button" @click="emit('exit')">返回宠物</button>
    </header>

    <div v-if="showTabs" class="tabs" role="tablist">
      <button
        type="button"
        role="tab"
        class="tab"
        :class="{ on: session.mode === 'feed' }"
        title="⌘1"
        @click="emit('switchBank', 'daily')"
      >
        日常<kbd>⌘1</kbd>
      </button>
      <button
        type="button"
        role="tab"
        class="tab"
        :class="{ on: session.mode === 'tricky' }"
        title="⌘2"
        @click="emit('switchBank', 'tricky')"
      >
        易错<kbd>⌘2</kbd>
      </button>
    </div>

    <div class="stats">
      <div class="stat">
        <span class="label">进度</span>
        <div class="bar"><i :style="{ width: progressPct + '%' }" /></div>
        <strong>{{ progressPct }}%</strong>
      </div>
      <div class="stat">
        <span class="label">正确率</span>
        <div class="bar acc"><i :style="{ width: accuracyPct + '%' }" /></div>
        <strong>{{ accuracyPct }}%</strong>
      </div>
      <div class="stat speed">
        <span class="label">速度</span>
        <strong>{{ speedLabel }}</strong>
        <span class="speed-sub">{{ speedSub }}</span>
      </div>
      <div class="stat food">
        <span class="label">小草</span>
        <strong>{{ pet.food }}/{{ pet.foodCapacity }}</strong>
        <span class="grass-prog">词 {{ pet.wordsProgress ?? 0 }}/{{ pet.wordsPerGrass ?? 10 }}</span>
      </div>
    </div>

    <div v-if="!isTricky" class="prompt" aria-live="polite">
      <span
        v-for="(c, i) in chars"
        :key="i"
        class="ch"
        :class="[c.status, { space: c.isSpace }]"
      >{{ c.ch }}</span>
    </div>

    <div v-else class="prompt tricky" aria-live="polite">
      <div class="sentence">
        <template v-for="(seg, i) in trickyBlocks" :key="i">
          <span v-if="seg.kind === 'literal'" class="cell literal">
            <span class="py-spacer" aria-hidden="true">&nbsp;</span>
            <span class="han punct">{{ seg.text }}</span>
          </span>
          <span
            v-else
            class="cell anchor"
            :class="[seg.status, { active: seg.active, focus: seg.focus }]"
          >
            <span v-if="seg.showPy" class="py-row">
              <span
                v-for="(pc, j) in seg.pyChars"
                :key="j"
                class="py-ch"
                :class="pc.status"
                :data-typed="pc.status === 'wrong' ? pc.typed : undefined"
              >{{ pc.ch }}</span>
            </span>
            <span v-else class="py-spacer" aria-hidden="true">&nbsp;</span>
            <span class="han" :class="{ muted: !seg.focus, wrong: seg.hasError }">{{ seg.han }}</span>
          </span>
        </template>
      </div>
      <p v-if="session.hintPinyin" class="hint-py">
        当前：{{ session.hintPinyin }}
      </p>
    </div>

    <p v-if="toast" class="toast">{{ toast }}</p>
    <p
      v-else-if="session.finished && (session.mode === 'feed' || session.mode === 'tricky')"
      class="toast done"
    >
      本段完成，即将进入下一段…
    </p>
    <p v-else-if="session.finished" class="toast done">本段完成！可返回宠物。</p>

    <VirtualKeyboard
      :expected-key="null"
      :pressed-key="pressedKey"
      @key="onKey"
    />
  </div>
</template>

<style scoped>
.panel {
  min-height: 100%;
  padding: 18px 22px 28px;
  box-sizing: border-box;
  overflow: auto;
  background:
    radial-gradient(1200px 400px at 20% -10%, #ffe8d6 0%, transparent 55%),
    linear-gradient(180deg, #fffaf4, #ffeede);
  color: #4a3428;
  font-family: "Nunito", "PingFang SC", "Hiragino Sans GB", sans-serif;
}

.top {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 12px;
}

h1 {
  margin: 0;
  font-size: 24px;
  letter-spacing: 0.02em;
}

.sub {
  margin: 4px 0 0;
  font-size: 13px;
  opacity: 0.75;
}

.ghost {
  border: 1px solid rgba(140, 100, 70, 0.3);
  background: rgba(255, 255, 255, 0.7);
  border-radius: 999px;
  padding: 8px 14px;
  cursor: pointer;
  color: #4a3428;
  font-weight: 700;
}

.tabs {
  display: inline-flex;
  gap: 6px;
  padding: 4px;
  margin-bottom: 14px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.55);
  border: 1px solid rgba(180, 120, 80, 0.18);
}

.tab {
  border: none;
  background: transparent;
  border-radius: 999px;
  padding: 7px 16px;
  font-weight: 800;
  color: #8d6e5a;
  cursor: pointer;
}

.tab kbd {
  margin-left: 6px;
  font-family: inherit;
  font-size: 10px;
  font-weight: 600;
  opacity: 0.5;
}

.tab.on {
  background: #fff;
  color: #4a3428;
  box-shadow: 0 1px 0 rgba(140, 100, 70, 0.2);
}

.stats {
  display: grid;
  grid-template-columns: 1.2fr 1.2fr 1fr 0.75fr;
  gap: 12px;
  margin-bottom: 18px;
}

.stat {
  display: grid;
  grid-template-columns: auto 1fr auto;
  align-items: center;
  gap: 8px;
  background: rgba(255, 255, 255, 0.65);
  border: 1px solid rgba(180, 120, 80, 0.18);
  border-radius: 14px;
  padding: 10px 12px;
}

.stat.food,
.stat.speed {
  grid-template-columns: auto 1fr;
  justify-content: space-between;
}

.stat.speed strong {
  justify-self: end;
  font-variant-numeric: tabular-nums;
}

.grass-prog,
.speed-sub {
  grid-column: 1 / -1;
  font-size: 11px;
  opacity: 0.7;
}

.label {
  font-size: 12px;
  opacity: 0.7;
}

.bar {
  height: 8px;
  border-radius: 999px;
  background: rgba(180, 120, 80, 0.15);
  overflow: hidden;
}

.bar i {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, #f6b26b, #f4a261);
}

.bar.acc i {
  background: linear-gradient(90deg, #8ecae6, #219ebc);
}

.prompt {
  min-height: 72px;
  margin-bottom: 12px;
  padding: 18px 16px;
  border-radius: 16px;
  background: #fff;
  border: 1px solid rgba(180, 120, 80, 0.2);
  font-size: 28px;
  line-height: 1.45;
  letter-spacing: 0.04em;
  font-family: "IBM Plex Mono", "SF Mono", Menlo, monospace;
  word-break: break-word;
  white-space: pre-wrap;
}

.prompt.tricky {
  font-family: "PingFang SC", "Hiragino Sans GB", sans-serif;
  font-size: 24px;
  line-height: 1.2;
  letter-spacing: 0;
  white-space: normal;
}

.sentence {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 16px 4px;
  padding-top: 14px;
}

.cell {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  min-width: 1em;
  padding: 2px 3px 3px;
  border-radius: 8px;
  border: 1px dashed transparent;
  box-sizing: border-box;
}

.cell.anchor.active {
  background: rgba(244, 162, 97, 0.18);
  border-color: rgba(244, 162, 97, 0.55);
}

.cell.anchor.focus .han {
  color: #1f1a17;
  font-weight: 800;
}

.cell.anchor.done.focus .han {
  color: #1f7a6c;
}

.py-row,
.py-spacer {
  display: inline-flex;
  justify-content: center;
  align-items: center;
  min-height: 16px;
  height: 16px;
  margin-bottom: 3px;
  font-family: "IBM Plex Mono", "SF Mono", Menlo, monospace;
  font-size: 13px;
  line-height: 1;
  letter-spacing: 0.01em;
}

.py-row {
  gap: 0;
}

.han {
  font-weight: 600;
  font-size: 24px;
  line-height: 1.15;
  color: #8d7b6b;
  white-space: nowrap;
}

.han.muted {
  color: #b5a497;
  font-weight: 500;
}

.han.punct {
  color: #c4b5a8;
  font-weight: 500;
}

.py-ch {
  color: #9a7b5f;
}

.cell.anchor.focus .py-ch {
  color: #6b5340;
  font-weight: 700;
}

.cell.anchor .py-ch.correct {
  color: #2a9d8f;
}

.cell.anchor .py-ch.wrong {
  position: relative;
  color: #e76f51;
  text-decoration: underline wavy #e76f51;
}

.py-ch.wrong::before {
  content: attr(data-typed);
  position: absolute;
  bottom: 100%;
  left: 50%;
  transform: translateX(-50%);
  margin-bottom: 2px;
  font-size: 11px;
  font-weight: 700;
  line-height: 1;
  color: #fff;
  background: #e76f51;
  border-radius: 3px;
  padding: 1px 3px;
}

.han.wrong {
  text-decoration: underline 2px #e76f51;
  text-underline-offset: 5px;
}

.py-ch.caret {
  background: rgba(244, 162, 97, 0.45);
  border-radius: 2px;
}

.hint-py {
  margin: 12px 0 0;
  font-size: 13px;
  font-weight: 700;
  color: #b56a2b;
  font-family: "IBM Plex Mono", Menlo, monospace;
}

.ch.space {
  display: inline-block;
  min-width: 0.55em;
}

.ch.correct {
  color: #2a9d8f;
}

.ch.wrong {
  color: #e76f51;
  text-decoration: underline wavy;
}

.ch.caret {
  background: rgba(244, 162, 97, 0.35);
  border-radius: 4px;
  box-shadow: 0 0 0 1px rgba(244, 162, 97, 0.5);
}

.ch.pending {
  color: #8d6e5a;
}

.toast {
  margin: 0 0 12px;
  font-size: 14px;
  font-weight: 700;
  color: #b56a2b;
}

.toast.done {
  color: #2a9d8f;
}
</style>
