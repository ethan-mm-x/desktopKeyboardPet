// 从 ECDICT 生成四级词书 assets/lessons/en-cet4.json。
// 词典原文件不入库，先下载：
//   mkdir -p .cache && curl -L -o .cache/ecdict.csv \
//     https://raw.githubusercontent.com/skywind3000/ECDICT/master/ecdict.csv
// 人工校正的释义写在 assets/lessons/en-cet4-fix.txt（每行：单词 释义），优先于自动释义。
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const SRC = new URL(".cache/ecdict.csv", root);
const FIX = new URL("assets/lessons/en-cet4-fix.txt", root);
const OUT = new URL("assets/lessons/en-cet4.json", root);
const WORD = /^[a-z]+$/;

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

function loadFixes() {
  const fixes = new Map();
  for (const [i, line] of readFileSync(FIX, "utf8").split("\n").entries()) {
    if (!line.trim() || line.startsWith("#")) continue;
    const m = line.match(/^([a-z]+)\s+(\S.*)$/);
    if (!m) throw new Error(`en-cet4-fix.txt 第 ${i + 1} 行格式错误`);
    fixes.set(m[1], m[2].trim());
  }
  return fixes;
}

if (!existsSync(SRC)) {
  console.error("缺少 .cache/ecdict.csv，下载方式见脚本开头注释");
  process.exit(1);
}

const [header, ...rows] = parseCsv(readFileSync(SRC, "utf8"));
const col = Object.fromEntries(header.map((name, i) => [name, i]));
const fixes = loadFixes();
const rank = (r) => Number(r[col.frq]) || Infinity;

const words = rows
  .filter((r) => WORD.test(r[col.word]) && r[col.tag]?.split(" ").includes("cet4"))
  .sort((a, b) => rank(a) - rank(b))
  .map((r) => ({
    word: r[col.word],
    phonetic: r[col.phonetic],
    gloss: fixes.get(r[col.word]) ?? autoGloss(r[col.translation]),
  }));

const unused = [...fixes.keys()].filter((w) => !words.some((x) => x.word === w));
if (unused.length) console.warn(`校正表里有不在词书中的词：${unused.join(", ")}`);

writeFileSync(OUT, `[\n${words.map((w) => `  ${JSON.stringify(w)}`).join(",\n")}\n]\n`);
console.log(`en-cet4.json: ${words.length} 词，其中人工校正 ${fixes.size} 个`);
