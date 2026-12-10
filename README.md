# Desktop Keyboard Pet

Mac 透明置顶桌宠：日常打字屯粮，点粑粑打字清理。Tauri 2 + Vue 3，本地存档，无服务器。

## 开发

```bash
npm install
npm run tauri dev
```

## 打包 DMG

```bash
npm run tauri build
```

产物通常在：

- `src-tauri/target/release/bundle/dmg/*.dmg`
- `src-tauri/target/release/bundle/macos/*.app`

未签名时首次打开可能需右键 → 打开。

## 玩法

- 点宠物：进入打字练习，段落正确率 ≥ 90% 加粮（粮仓上限 + 今日上限）
- 点粑粑：短清理关，通关铲掉
- 宠物会不定时吃粮、拉粑粑；退出后下次打开会温和补算
