<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  expectedKey?: string | null;
  pressedKey?: string | null;
}>();

const emit = defineEmits<{
  key: [value: string];
}>();

const rows = [
  ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
  ["a", "s", "d", "f", "g", "h", "j", "k", "l"],
  ["z", "x", "c", "v", "b", "n", "m"],
];

const expected = computed(() => {
  const k = props.expectedKey;
  if (!k) return "";
  if (k === " ") return "space";
  return k.toLowerCase();
});

function cls(key: string) {
  const id = key === " " ? "space" : key;
  return {
    key: true,
    wide: key === " " || key === "Backspace",
    expected: expected.value === id || (key !== " " && expected.value === key),
    pressed: props.pressedKey === key || (key === " " && props.pressedKey === "Space"),
  };
}
</script>

<template>
  <div class="keyboard" @mousedown.prevent>
    <div v-for="(row, ri) in rows" :key="ri" class="row" :class="'r' + ri">
      <button
        v-for="k in row"
        :key="k"
        type="button"
        :class="cls(k)"
        @click="emit('key', k)"
      >
        {{ k }}
      </button>
    </div>
    <div class="row bottom">
      <button type="button" :class="cls(' ')" @click="emit('key', ' ')">space</button>
      <button type="button" :class="cls('Backspace')" @click="emit('key', 'Backspace')">
        ⌫
      </button>
    </div>
  </div>
</template>

<style scoped>
.keyboard {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  border-radius: 18px;
  background: linear-gradient(180deg, #fff7ef, #ffe8d6);
  border: 1px solid rgba(180, 120, 80, 0.25);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.8);
}

.row {
  display: flex;
  justify-content: center;
  gap: 6px;
}

.r1 {
  padding-left: 14px;
}

.r2 {
  padding-left: 28px;
}

.key {
  min-width: 42px;
  height: 42px;
  border-radius: 10px;
  border: 1px solid rgba(140, 100, 70, 0.25);
  background: #fff;
  color: #4a3428;
  font-weight: 700;
  font-size: 14px;
  text-transform: lowercase;
  cursor: pointer;
  box-shadow: 0 2px 0 rgba(140, 100, 70, 0.2);
}

.key.wide {
  min-width: 120px;
}

.key.expected {
  background: #ffd6a5;
  border-color: #f4a261;
  transform: translateY(-1px);
  box-shadow: 0 0 0 2px rgba(244, 162, 97, 0.35);
}

.key.pressed {
  background: #f4a261;
  color: #fff;
  transform: translateY(1px);
  box-shadow: none;
}

.key:active {
  transform: translateY(1px);
  box-shadow: none;
}
</style>
