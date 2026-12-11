# 水豚桌宠精灵表提示词

流程：`GenerateImage` 出原图（纯 `#FF00FF` 背景）→ `generate2dsprite.py process` 抠色、切帧、对齐 → 152x152 透明 PNG 放到 `src/assets/pet/<state>/<state>-N.png` → 在 `src/assets/pet/pet.json` 里登记。

原图存 `assets/sprites/raw/<state>-raw.png`，参考图统一用 `src/assets/pet/idle/idle-1.png`（趴姿）或 `src/assets/pet/rise/rise-2.png`（站姿）。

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
| sleepy | idle-1 | lying down eyes half closed / eyes closed head lowered / eyes closed deeper breath / eyes closed head slightly raised |
| happy | rise-2 | standing: eyes happy arcs / small hop off ground / landing squash / eyes happy arcs smile |
| walk | rise-2 | standing side view walking LEFT: legs step A / legs passing / legs step B / legs passing |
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
