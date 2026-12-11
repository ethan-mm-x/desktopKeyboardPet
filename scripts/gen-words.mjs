// 从 ECDICT 生成四级词书 assets/lessons/en-cet4.json。
// 词典原文件不入库，先下载：
//   mkdir -p .cache && curl -L -o .cache/ecdict.csv \
//     https://raw.githubusercontent.com/skywind3000/ECDICT/master/ecdict.csv
// 释义全部取自 ECDICT 原文，不做人工改写。
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const SRC = new URL(".cache/ecdict.csv", root);
const OUT = new URL("assets/lessons/en-cet4.json", root);
const WORD = /^[a-z]+$/;
/** 词频最高的这些词过于基础，不收录 */
const SKIP_MOST_COMMON = 500;

function parseCsv(text) {
  const rows = [];
  let row = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') field += c, i++;
      else if (c === '"') quoted = false;
      else field += c;
    } else if (c === '"') quoted = true;
    else if (c === ",") row.push(field), (field = "");
    else if (c === "\n") row.push(field), rows.push(row), (row = []), (field = "");
    else if (c !== "\r") field += c;
  }
  if (field || row.length) row.push(field), rows.push(row);
  return rows;
}

/** 每种词性取前 2 个义项（去重），最多 3 种词性；跳过 [计] [医] 等专业释义。 */
function autoGloss(translation) {
  return translation
    .split("\\n")
    .filter((line) => line && !line.startsWith("["))
    .map((line) => {
      const [tag, ...rest] = line.split(" ");
      const senses = [...new Set(rest.join(" ").split(/[,，;；]/).map((s) => s.trim()))]
        .filter(Boolean)
        .slice(0, 2);
      return `${tag} ${senses.join("，")}`;
    })
    .slice(0, 3)
    .join("；");
}

/** ECDICT 音标是 ASCII 变体（' 主重音、. , 次重音、: 长音、\ 为 ɜ、^ 为 ɡ），转成 IPA；多读音只取第一个。 */
const IPA = { "'": "ˈ", ".": "ˌ", ",": "ˌ", ":": "ː", "\\": "ɜ", "^": "ɡ", "ә": "ə", "є": "e" };

function ipa(phonetic) {
  return phonetic
    .split(". ")[0]
    .replace(/\\+/g, "\\")
    .replace(/./g, (c) => IPA[c] ?? c);
}

if (!existsSync(SRC)) {
  console.error("缺少 .cache/ecdict.csv，下载方式见脚本开头注释");
  process.exit(1);
}

const [header, ...rows] = parseCsv(readFileSync(SRC, "utf8"));
const col = Object.fromEntries(header.map((name, i) => [name, i]));
const rank = (r) => Number(r[col.frq]) || Infinity;

const words = rows
  .filter((r) => WORD.test(r[col.word]) && r[col.tag]?.split(" ").includes("cet4"))
  .sort((a, b) => rank(a) - rank(b))
  .slice(SKIP_MOST_COMMON)
  .map((r) => ({
    word: r[col.word],
    phonetic: ipa(r[col.phonetic]),
    gloss: autoGloss(r[col.translation]),
  }));

writeFileSync(OUT, `[\n${words.map((w) => `  ${JSON.stringify(w)}`).join(",\n")}\n]\n`);
console.log(`en-cet4.json: ${words.length} 词`);
