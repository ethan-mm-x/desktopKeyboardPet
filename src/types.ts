export type Mood = "happy" | "hungry" | "dirty" | "sleepy";
export type PracticeMode = "feed" | "tricky" | "clean" | "words";
export type PracticeBank = "daily" | "tricky" | "words";

export interface WordStats {
  newToday: number;
  dailyNew: number;
  due: number;
  learned: number;
  total: number;
}

export interface Poop {
  id: string;
  createdAt: string;
}

export interface PetSnapshot {
  food: number;
  foodCapacity: number;
  foodEarnedToday: number;
  dailyFoodCap: number;
  wordsProgress: number;
  wordsPerGrass: number;
  poops: Poop[];
  poopSoftCap: number;
  mood: Mood;
  anim: string;
  accuracyThreshold: number;
  practicing: boolean;
  wordStats: WordStats;
  cheer: number;
  sigh: number;
}

export interface SegmentView {
  kind: "literal" | "pinyin" | string;
  text: string;
  han: string | null;
  py: string | null;
  phonetic: string | null;
  typed: string;
  status: string;
  active: boolean;
  focus: boolean;
}

export interface TypingView {
  mode: PracticeMode;
  target: string;
  typed: string;
  caret: number;
  correct: number;
  total: number;
  accuracy: number;
  progress: number;
  finished: boolean;
  expectedKey: string | null;
  poopId: string | null;
  segments: SegmentView[];
  activeAnchor: number | null;
  hintPinyin: string | null;
}

export interface PracticeStart {
  session: TypingView;
  pet: PetSnapshot;
}

export interface KeyResult {
  session: TypingView;
  pet: PetSnapshot;
  granted: number;
  cleared: boolean;
  grantReason: string | null;
}
