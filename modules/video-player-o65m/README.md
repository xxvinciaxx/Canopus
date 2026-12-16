# video-player-o65m (MVP v0.1.0)

基于 REDMI Watch 5 eSIM (`o65m`, FW `3.110.078`) 原生固件 `lvx_video_*` 控件 + `mediad` (`movie_async@Video0`) + **Hantro x170 硬件 VPU** + **VG-Lite 2D GPU** + `/dev/audio/pcm0p` 音画同步管线的 Canopus 视频播放器 MVP。

## 打包内容

- `Canopus.toml` / `video_player.c` — Canopus target C 模块源码（零 libc、零启动期副作用，退出自动释放 `Vtun_Video`）
- `assets/video_demo_15s.mp4` — 15 秒实机测试片源（`432x512` 16 像素对齐、H.264 Main Level 3.1 `yuv420p` 30fps 无 B 帧 + AAC-LC 44.1kHz 单声道 64kbps，带每秒整点音画同步提示音与动态进度条，约 1.26 MB）

## 编译、推片与运行

### 1. 构建模块（Mac 端）

确保使用的是 `feat/o65m` 最新构建的 `canopus` CLI（会写入带 Thumb 位的 `e_entry`）：

```bash
cd ~/redmiwatch5esim/Canopus
canopus build --module modules/video-player-o65m --target redmi-watch-5-esim-3.110.078
```

安装并启用模块：

```bash
./target/release/canopus-push install ~/redmiwatch5esim/Canopus/modules/video-player-o65m/dist/video_player-0.1.0.canopus
./target/release/canopus-push enable video_player
./target/release/canopus-push activate video_player
```

### 2. 推送 15 秒测试视频到手表 `/data/`

模块按顺序自动检测 `/data/video_demo.mp4`、`/data/video_demo_15s.mp4`、`/data/test.mp4`、`/data/video.mp4`：

```bash
# 方式 A：USB ADB
adb push assets/video_demo_15s.mp4 /data/video_demo.mp4

# 方式 B：如果已启 bt-net / HTTP，可直接在手表 NSH 里拉取
```

### 3. 自压其他片源的推荐 `ffmpeg` 参数

```bash
ffmpeg -i input.mp4 \
  -vf "scale=432:512:force_original_aspect_ratio=decrease,pad=432:512:(ow-iw)/2:(oh-ih)/2:black" \
  -c:v libx264 -profile:v main -level:v 3.1 -pix_fmt yuv420p \
  -r 30 -g 30 -bf 0 -crf 24 -maxrate 600k -bufsize 1200k \
  -c:a aac -b:a 64k -ar 44100 -ac 1 \
  -movflags +faststart output_watch.mp4
```

## 交互说明

- 在手表 **Canopus Manager** → **视频播放器** → 点击 **全屏硬解播放**。
- 播放时点击画面任意位置可 **显示/隐藏** 顶部状态栏和底部控制条（**暂停/继续**、**重播**、**退出**）。
- 退出时自动调用 `lvx_video_stop()` 释放全局唯一的 `Vtun_Video` 通道并归还 `wakelock`。
