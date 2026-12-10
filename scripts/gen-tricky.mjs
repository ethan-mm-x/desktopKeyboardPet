// 把 assets/lessons/zh-tricky.txt 编译成 zh-tricky.json（Rust 端 include_str! 读取）。
import { readFileSync, writeFileSync } from "node:fs";
import { pinyin } from "pinyin-pro";

const SRC = new URL("../assets/lessons/zh-tricky.txt", import.meta.url);
const OUT = new URL("../assets/lessons/zh-tricky.json", import.meta.url);
const HAN = /^\p{Script=Han}+$/u;
const PY = /^[a-z]+$/;

function parseToken(tok) {
  const focus = tok.startsWith("[") && tok.endsWith("]");
  const [han, py] = (focus ? tok.slice(1, -1) : tok).split("|");
  return { han, py, focus };
}

function compileLine(line, lineNo) {
  const words = line.split(/\s+/).filter(Boolean).map(parseToken);
  // 整句一起转拼音，让多音字能参考上下文
  const sentence = words.filter((w) => HAN.test(w.han)).map((w) => w.han).join("");
  const syllables = pinyin(sentence, { toneType: "none", type: "array", v: true });
  let at = 0;

  const segs = words.map((w) => {
    if (!HAN.test(w.han)) {
      if (w.focus || w.py) throw new Error(`第 ${lineNo} 行：标点 "${w.han}" 不能标记`);
      return { kind: "literal", text: w.han };
    }
    const n = [...w.han].length;
    const py = w.py ?? syllables.slice(at, at + n).join("");
    at += n;
    if (!PY.test(py)) throw new Error(`第 ${lineNo} 行：「${w.han}」拼音非法：${py}`);
    return { kind: "pinyin", han: w.han, py, focus: w.focus };
  });

  if (!segs.some((s) => s.kind === "pinyin" && s.focus)) {
    throw new Error(`第 ${lineNo} 行：至少要有一个 [易错词]`);
  }
  return segs;
}

const sentences = readFileSync(SRC, "utf8")
  .split("\n")
  .map((line, i) => [line.trim(), i + 1])
  .filter(([line]) => line && !line.startsWith("#"))
  .map(([line, no]) => compileLine(line, no));

const json = `[\n${sentences.map((s) => `  ${JSON.stringify(s)}`).join(",\n")}\n]\n`;
writeFileSync(OUT, json);
console.log(`zh-tricky.json: ${sentences.length} 句`);
