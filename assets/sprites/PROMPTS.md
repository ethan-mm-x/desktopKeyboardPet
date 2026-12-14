# 水豚桌宠精灵表提示词

## 为什么现在清晰、没有白洞（后续一律照此）

**清晰：** 原图约 1024×1024，切成 2×2 后每格约 500px，再用 LANCZOS 缩到 152×152。先画大再缩小，等同超采样，边缘比直接出小图干净。四帧共用一个缩放比例、底边对齐，不会忽大忽小。

**没有白洞：关键在抠图，不在“画得更细”。**

老流程的白洞 / 杂边来自两件事：

1. **按“离纯品红 `#FF00FF` 多远”抠色。** 生成器实际给出的背景经常是暗玫红（大约 `RGB 213,27,108`），不是纯品红。离纯品红不够近的像素被当成角色，轮廓外留下一圈红 / 白杂点。
2. **按颜色全局抠。** 腮红、鼻头是粉色，和背景色接近，会被一起抠掉，身体上出现白洞。

现行抠图在 [`scripts/process-sprite.py`](../../scripts/process-sprite.py)：

1. **背景色从四角采样**，不假定一定是 `#FF00FF`。
2. **只抠和图片边缘连通的那片背景。** 被轮廓围住的粉色（腮红等）怎么都不抠。
3. **边缘半透明过渡**，去掉锯齿和色边。
4. **丢掉碎点**，JPG 压缩杂点清掉。

所以后续出图**禁止**再用技能自带的 `generate2dsprite.py process` 做最终产物；一律走下面的流程。

## 固定流程

```text
GenerateImage（参考干净新帧，要求品红底）
  → 原图存 assets/sprites/raw/<state>-raw.jpg
  → python3 scripts/process-sprite.py ... → src/assets/pet/<state>/
  → 深色背景预览检查轮廓
  → 在 src/assets/pet/pet.json 登记
```

参考图优先用已经重画过的干净新帧（`stand/stand-1.png`、`eat/eat-4.png`、`idle/idle-1.png`），不要用带杂边的老 `rise` 帧。

## 固定特征（每次都原样带上）

```text
Invariants: the same original chubby cartoon capybara as the reference image: warm light-brown rounded body, slightly darker brown small rounded ear, small dark bean eyes, darker oval snout area, soft pink blush cheek, short stubby legs, one small orange (mandarin) with a green leaf sitting on its back. Head faces LEFT in every cell. Thin warm-brown hand-drawn outline, flat pastel fills, no gradients, soft kawaii sticker style. Same scale, proportions, palette, line weight in every cell.
```

## 精灵表模板

```text
Use case: animation sheet for an existing character
Asset type: macOS desktop pet sprite sheet, exact 2 columns by 2 rows, 4 equal cells
Input image: Image 1 is the identity reference. Preserve it exactly; only the pose changes.
Primary request: <动作描述，按 左上→右上→左下→右下 写四帧>
<固定特征>
Composition: exactly one full-body capybara centered in each cell, body inside the central 65% safe area, bottom of the body on the same baseline in every cell, generous padding, nothing crosses a cell edge.
Background: perfectly flat uniform solid #FF00FF across the whole canvas and gutters. No shadow, floor, gradient, grid line, border. Do not use #FF00FF in the character.
Constraints: no text, no labels, no symbols, no motion lines, no extra props except the orange, no extra characters, no watermark, no 3D, no pixel art.
```

提示词里仍要写 `#FF00FF`（让模型尽量给纯色底）。真正抠色时**不要**死磕这个色值，交给 `process-sprite.py` 从四角采样。

## 各动作的 Primary request

| state | 参考图 | 四帧描述 |
| --- | --- | --- |
| eat | idle-1 | lying down, munching a short green grass blade: mouth closed / mouth open with grass / chewing cheeks puffed / mouth closed content |
| stand | happy-1 | calm standing breathing: neutral / slight inhale / tiny head lift / slight exhale |
| idle | eat-4 | lying breathing: neutral / slight inhale / tiny head lift / slight exhale |
| blink | idle-1 | 不要整张精灵表重画闭眼（模型几乎画不变）。在干净 idle 上擦眼后手绘：睁 / 半闭 / 全闭弧 / 半闭 |
| sleepy | eat-4 | dozing off: eyes half closed / head drooping eyes closed / head resting on paws / jerking up one eye barely open |
| happy | stand-1 | joyful jump: crouch happy arc eyes / mid-air legs tucked / landing squash / standing proud big smile（处理时加 `--lift 0,14,0,0` 保留腾空） |
| confused | stand-1 | head tilted dot eyes wavy mouth / tilted further one ear drooping / tilted other way paw lifted thinking / upright puzzled small open mouth |
| walk | walk-1 + walk-2 | 两张图拼成：`walk-raw.jpg`（2x2，迈开 A / 收腿 / 迈开 A / 收腿，`--union --lift 0,2,0,2`）取第 1、2、4 帧；`walk-b-raw.jpg`（单帧，另一对对角腿迈开）用 `register-frame.py` 配准到第 1 帧后作为第 3 帧；后腿再用 `swing-legs.py --hip 131 --x0 88` 错切：第 1 帧 `--dx 4`（往后蹬），第 3 帧 `--dx -7`（往前迈） |
| shake | stand-1 | standing, head turned slightly left / head center / head turned slightly right / head center (shaking head "no") |
| cute | stand-1 | standing: head tilted with sparkly eyes / one front paw raised / head tilted other way / both cheeks blushing more |

walkRight 不单独出图：运行时把 walk 帧镜像。

## 处理命令

```bash
python3 scripts/process-sprite.py assets/sprites/raw/<state>-raw.jpg src/assets/pet/<state> <state>
```

可选：

- `--lift 0,14,0,0`：某帧抬高（跳跃）
- `--union`：按后背对齐，防走路身体左右抖

出图后必须用深色底预览：轮廓外不应有红 / 白杂点，腮红不应被挖空。

## 无眼睛帧（视线跟随用）

不用 AI 重画，直接确定性擦除，保证其余像素一个不变：

```bash
python3 scripts/erase-eye.py src/assets/pet/noeye src/assets/pet/idle/idle-{1,2,3,4}.png
```

脚本输出每帧眼睛中心坐标（152x152 像素坐标），填进 `pet.json` 的 `eyes.anchors`。

## 踩过的坑

- 白洞 / 杂边：不要用“离纯品红多远”的全局抠色；用四角采样 + 只抠连通到边缘的背景。
- 模型画不出“左右腿交替”的细微步态，6 帧或单独改图都会画成同一个迈腿姿势。让它在同一张图里交替画“迈开 / 收腿”两种差别大的姿势才稳定。
- 同一张图里模型只会画同一对腿迈开（深色远侧前腿）；另一对（浅色近侧前腿）只在单独改图时偶然出现过。
- 不同图里的帧比例不一样，直接拼会一胀一缩。必须用 `scripts/register-frame.py <ref> <src> <out>` 按躯干宽度缩放、后背和底边对齐后再用。
- 后腿模型怎么画都几乎不动，用 `scripts/swing-legs.py` 对肚皮线以下做水平错切补摆动；`--hip` 要放在肚皮线下方，否则轮廓会断。
- 生成图的第二行通常比第一行偏上，不要依赖原图里的垂直位置，起伏用 `--lift` 手动给。
- 眨眼闭眼：整张精灵表几乎画不变，在干净 idle 上擦眼后手绘更稳。
