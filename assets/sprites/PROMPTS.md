# 水豚桌宠精灵表提示词

流程：`GenerateImage` 出原图（纯 `#FF00FF` 背景）→ `generate2dsprite.py process` 抠色、切帧、对齐 → 152x152 透明 PNG 放到 `src/assets/pet/<state>/<state>-N.png` → 在 `src/assets/pet/pet.json` 里登记。

原图存 `assets/sprites/raw/<state>-raw.png`，参考图优先用已经重画过的干净新帧（如 `stand/stand-1.png`、`eat/eat-4.png`），不要用带杂边的老 `idle` / `rise` 帧。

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

## 各动作的 Primary request

| state | 参考图 | 四帧描述 |
| --- | --- | --- |
| eat | idle-1 | lying down, munching a short green grass blade: mouth closed / mouth open with grass / chewing cheeks puffed / mouth closed content |
| stand | happy-1 | calm standing breathing: neutral / slight inhale / tiny head lift / slight exhale |
| sleepy | eat-4 | dozing off: eyes half closed / head drooping eyes closed / head resting on paws / jerking up one eye barely open |
| happy | stand-1 | joyful jump: crouch happy arc eyes / mid-air legs tucked / landing squash / standing proud big smile（处理时加 `--lift 0,14,0,0` 保留腾空） |
| confused | stand-1 | head tilted dot eyes wavy mouth / tilted further one ear drooping / tilted other way paw lifted thinking / upright puzzled small open mouth |
| walk | walk-1 + walk-2 | 两张图拼成：`walk-raw.jpg`（2x2，迈开 A / 收腿 / 迈开 A / 收腿，`--union --lift 0,2,0,2`）取第 1、2、4 帧；`walk-b-raw.jpg`（单帧，另一对对角腿迈开）用 `register-frame.py` 配准到第 1 帧后作为第 3 帧；后腿再用 `swing-legs.py --hip 131 --x0 88` 错切：第 1 帧 `--dx 4`（往后蹬），第 3 帧 `--dx -7`（往前迈） |
| shake | rise-2 | standing, head turned slightly left / head center / head turned slightly right / head center (shaking head "no") |
| cute | rise-2 | standing: head tilted with sparkly eyes / one front paw raised / head tilted other way / both cheeks blushing more |

walkRight 不单独出图：运行时把 walk 帧镜像。

## 处理命令

```bash
python3 scripts/process-sprite.py assets/sprites/raw/<state>-raw.jpg src/assets/pet/<state> <state>
```

背景色从四角自动采样，只抠和边缘连通的背景，所以腮红这类接近背景的粉色不会被抠掉。四帧共用一个缩放比例，宽度贴满 4..148，底边对齐 148，和老帧一致。

## 无眼睛帧（视线跟随用）

不用 AI 重画，直接确定性擦除，保证其余像素一个不变：

```bash
python3 scripts/erase-eye.py src/assets/pet/noeye src/assets/pet/idle/idle-{1,2,3,4}.png
```

脚本输出每帧眼睛中心坐标（152x152 像素坐标），填进 `pet.json` 的 `eyes.anchors`。

## 踩过的坑

- 模型画不出“左右腿交替”的细微步态，6 帧或单独改图都会画成同一个迈腿姿势。让它在同一张图里交替画“迈开 / 收腿”两种差别大的姿势才稳定。
- 同一张图里模型只会画同一对腿迈开（深色远侧前腿）；另一对（浅色近侧前腿）只在单独改图时偶然出现过。
- 不同图里的帧比例不一样，直接拼会一胀一缩。必须用 `scripts/register-frame.py <ref> <src> <out>` 按躯干宽度缩放、后背和底边对齐后再用。
- 后腿模型怎么画都几乎不动，用 `scripts/swing-legs.py` 对肚皮线以下做水平错切补摆动；`--hip` 要放在肚皮线下方，否则轮廓会断。
- 生成图的第二行通常比第一行偏上，不要依赖原图里的垂直位置，起伏用 `--lift` 手动给。
