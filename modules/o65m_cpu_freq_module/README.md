# o65m CPU 频率档位切换（平铺文件包）

本压缩包内所有文件直接平铺在根目录，无嵌套子目录：

- `Canopus.toml` — Canopus 模块配置
- `cpu_freq.c` — Canopus 原生调频 UI 模块源码
- `ui_boost.c` — 升级版 WAMR 调频后端（v2.0，支持 200 / 333 / 500 MHz 与按需/常驻策略）
- `README.md` — 本说明

## 1. 一键放入仓库并编译推送 Canopus 模块（Mac）

```bash
unzip -o ~/Downloads/o65m_cpu_freq_module.zip -d /tmp/o65m_cpu_freq && \
mkdir -p ~/redmiwatch5esim/Canopus/modules/cpu-freq-o65m && \
cp /tmp/o65m_cpu_freq/Canopus.toml /tmp/o65m_cpu_freq/cpu_freq.c ~/redmiwatch5esim/Canopus/modules/cpu-freq-o65m/ && \
cp /tmp/o65m_cpu_freq/ui_boost.c ~/redmiwatch5esim/RedmiWatch5-ReserchNote/debug_bridge/ui_boost.c && \
cd ~/redmiwatch5esim/Canopus && \
cargo run -p canopus-cli -- build --manifest modules/cpu-freq-o65m/Canopus.toml --target redmi-watch-5-esim-3.110.078 && \
cargo run -p canopus-cli -- package --manifest modules/cpu-freq-o65m/Canopus.toml && \
~/Downloads/canopus-push install modules/cpu-freq-o65m/dist/cpu_freq-1.0.0.canopus && \
~/Downloads/canopus-push activate cpu_freq
```

## 2. 编译新版 `ui_boost.wasm`（Mac）

```bash
/opt/homebrew/opt/llvm/bin/clang --target=wasm32 -Os -nostdlib -fno-builtin \
  -Wl,--no-entry -Wl,--export=main -Wl,--allow-undefined \
  -o ~/redmiwatch5esim/RedmiWatch5-ReserchNote/debug_bridge/ui_boost.wasm \
  ~/redmiwatch5esim/RedmiWatch5-ReserchNote/debug_bridge/ui_boost.c
```

## 3. 手表端热替换新版 `ui_boost.wasm`（免刷机）

把新编好的 `ui_boost.wasm` 放到手表 `/data/ui_boost.wasm` 后，在手表 `ap>` shell 执行：

```sh
echo 1 > /data/no_uiboost
sleep 3
rm /data/no_uiboost
iwasm --interp --heap-size=16384 /data/ui_boost.wasm &
```

持久化时直接用 `patch_quickapp_romfs.py --inject-ui-boost debug_bridge/ui_boost.wasm` 打入 `vela_quickapp.bin`。
