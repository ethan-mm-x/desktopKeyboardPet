# 蕾蕾表情状态

运行时只播蕾蕾。帧表在 [`src/assets/pets/leilei/pet.json`](../../src/assets/pets/leilei/pet.json)，播放在 [`src/components/PetStage.vue`](../../src/components/PetStage.vue)。旧水豚精灵在 `src/assets/pet/`，不参与播放。

人物固定：丸子头、圆框眼镜、白开衫、棕色内搭、碎花裙。画面左侧橘猫，右侧三花。三人坐在同一底边上，白描边贴纸风格。每态 4 帧，输出 160×208。

## 播放优先级

一次性动作盖过一切。播完后按当时的条件回到循环态。

```mermaid
flowchart TD
  oneShot{一次性动作中}
  practicing{正在练习}
  hover{鼠标在身上}
  night{夜里 23 点到 7 点}
  oneShot -->|是| shot[happy cute confused sad yawn wink]
  oneShot -->|否| practicing
  practicing -->|是| stand[stand 循环]
  practicing -->|否| hover
  hover -->|是| hoverLoop[hover 眨眼循环]
  hover -->|否| night
  night -->|是| sleepy[sleepy 循环]
  night -->|否| lie[lie 循环]
```

`Mood` 里的 `hungry` / `dirty`，以及快照里的 `anim`，不参与选帧。心情只区分夜里睡觉和白天：本地时间 23:00–07:00 为 `sleepy`，其余为 `happy`。

## 循环态

| state | 时长 | 何时播放 | 画面 |
| --- | --- | --- | --- |
| `lie` | 700ms | 白天、没在练习、鼠标不在身上 | 坐姿浅笑，双眼睁开，呼吸很轻 |
| `stand` | 700ms | 练习窗口开着 | 同一坐姿，浅笑呼吸 |
| `hover` | 1600, 80, 140, 80 | 鼠标停在不透明像素上，且没在练习 | 睁眼停留，半闭，全闭，半闭。两只猫跟着眨眼 |
| `sleepy` | 900ms | 心情是 `sleepy`，且没有更高优先级 | 闭眼，头上有 Z，两只猫睡着 |

`hover` 只在鼠标还停着时循环。点下去会打开练习，练习一开始就切到 `stand`。

## 一次性动作

`loops` 为 1 或 2。`oneShotMs` 用帧时长乘轮数，到点后清掉，再按上表选循环态。

| state | 时长 | 轮数 | 何时播放 | 画面 |
| --- | --- | --- | --- | --- |
| `happy` | 200ms | 2 | `cheer` 增加。段落正确率 ≥ 90% 时后端加一 | 侧身看三花并笑，再坐正。两只猫跟着笑 |
| `cute` | 420ms | 1 | 鼠标刚移到身上，三分之一 | 抬手挥一下，大笑，脸颊更红。三花抬头看她 |
| `confused` | 480ms | 1 | 鼠标刚移到身上，三分之一 | 歪头，手托下巴，头旁一个问号。猫抬头看 |
| `sad` | 420ms | 1 | `sigh` 增加。段落正确率不够 90% 时后端加一 | 见下方四帧 |
| `yawn` | 400, 520, 700, 400 | 1 | 心情从非 `sleepy` 变成 `sleepy` | 见下方四帧 |
| `wink` | 220, 90, 160, 140 | 1 | 鼠标刚移到身上，三分之一 | 见下方四帧 |

练习进行中也会播 `happy` 和 `sad`，因为一次性动作优先于 `stand`。桌宠窗口听 `pet-updated`，练习窗口里的结算会传过来。

打哈欠只在心情切换时播，不在启动时补播。启动时已经是夜里，直接进 `sleepy`。哈欠播完若仍是夜里，回到 `sleepy` 循环。

悬停随机三等分，不再留“只眨眼”的空档。一次性动作播完后，鼠标还在身上就回到 `hover`。

正确率不够时，练习窗口仍显示“正确率不够，自动下一段”。`sigh` 只负责让桌宠播 `sad`。

## 新增三套的四帧

阅读顺序都是左上、右上、左下、右下。坐姿、衣服、两只猫的左右位置和比例与 `stand-1` 相同，只改表情和下面写到的手。

### sad

1. 浅笑收起，嘴角放平，眼睛仍睁着。
2. 眼睛略向下，嘴角轻轻往下。橘猫耳朵搭下一点。
3. 眼睛更低，轻轻撇嘴。三花耳朵也搭下。
4. 停在委屈：眼睛向下，小撇嘴，两只猫安静坐着。

### yawn

1. 嘴张开一点，眼睛开始往下合，一只手抬到嘴边。
2. 嘴张大，眼睛闭上，手挡在嘴前。两只猫眼睛眯起。
3. 哈欠顶点：嘴张到最大，眼睛紧闭，手仍挡着。两只猫闭上眼。这一帧停最久。
4. 嘴合上，眼睛半睁，手放下。两只猫仍然闭眼。下一态可以接 `sleepy`。

### wink

1. 双眼睁开，浅笑。和站立第一帧同一表情。
2. 她自己的左眼闭成一条弧，右眼仍睁着，浅笑。
3. 左眼继续闭着，笑得更明显。三花跟着眯一下。
4. 双眼重新睁开，留下浅笑。两只猫也睁眼。

## 出图

参考图用已经抠干净的 [`src/assets/pets/leilei/stand/stand-1.png`](../../src/assets/pets/leilei/stand/stand-1.png)。生成 1024×1024、四格等分、整张纯 `#FF00FF` 底，原图存 `assets/sprites/raw/leilei-<state>-raw.jpg`。不要在角色身上用品红。

```bash
python3 scripts/process-sprite.py assets/sprites/raw/leilei-<state>-raw.jpg \
  src/assets/pets/leilei/<state> <state> --width 160 --height 208
```

抠图从四角采样背景，只去掉连到画布边缘的那一片，所以腮红不会被挖空。出图后用深色底看一遍：轮廓外没有红边或白点，身上没有白洞，四帧人的大小和底边一致。通过后再把四条帧路径写进 `pet.json`。
