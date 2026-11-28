# atrac_decoder (Rust)

[English](README.md) | **中文**

一个自包含的 Rust 解码器，支持三种传统变换音频 profile：

| Profile | 家族    | 帧字节       | 说明 |
|---------|---------|-------------|------|
| `SP`    | ATRAC1  | 212 / 声道  | 每声道 512 样本，两级合成 QMF |
| `LP2`   | ATRAC3  | 384         | 每声道 1024 样本，约 132 kbps |
| `LP4`   | ATRAC3  | 192         | 每声道 1024 样本，约 66 kbps，联合立体声 |

这是对一个冻结参考解码器的 **1:1 数值移植**。每一步浮点运算都复现参考实现的
精确精度（`f32`/`f64`）与运算顺序。系数表用三种方式产生，且都逐位验证与参考
一致：有简单公式的用**闭式函数生成**（`src/gen.rs`，例如 `scale[i] = 2^((i-15)/3)`、
增益斜坡，以及由紧凑码本重建的 VLC 查找表），DSP 内核用**精确 IEEE-754 位模式
常量**（`src/atrac3/consts.rs`），其余真·提取的 twiddle/置换数据用**紧凑的源码内
数值数组**（`src/atrac1/data.rs`、`src/atrac3/data.rs`）。无二进制资产、无第三方依赖。
对合法码流，解码出的 PCM 与参考**逐位一致**。

## 构建

```
cargo build --release
```

## 用法

```
atrac <sp|lp2|lp4|auto> <输入> <输出> \
      [--format raw|oma] [--wav] [--sp-tail-zero] \
      [--input-channels 1|2] [--output-channels 1|2]
```

* `SP` 读取裸交织帧（需先剥掉 `.aea` 容器头）。`--sp-tail-zero` 用一个末尾全零
  声音单元冲刷最后一帧。
* `LP2`/`LP4` 读裸帧，或用 `--format oma` 读 96 字节的 EA3/OMA 容器。
* `auto` 按文件内容自动识别容器——`.aea`（AEA → SP）、`EA3`/`.oma`（→ LP2/LP4），
  或 RIFF/WAVE 的 ATRAC3 码流（`wFormatTag` 0x0270，例如 MiniDisc 导出成 `.wav`
  的 LP2/LP4），自动剥头，并**始终输出 WAV**。一条命令通吃所有文件。
* 输出是裸小端 PCM16，或加 `--wav` 输出 44.1 kHz 的 WAV。
* `<输出>` 可写成 `-`，把解码字节流**输出到 stdout**（stdout 只承载音频，报错走
  stderr）。在 Windows 上做管道/重定向请用 **cmd**（`>` / `|` 是字节安全的）——
  PowerShell 的 `>`/`Out-File` 会破坏二进制数据。

```
atrac sp   stream.raw  out.wav  --wav --sp-tail-zero
atrac lp2  clip.oma    out.wav  --wav --format oma
atrac lp4  clip.oma    out.wav  --wav --format oma
atrac auto song.aea    out.wav            REM 自动识别容器，输出 WAV
atrac auto song.oma    -                  REM WAV 流式写到 stdout（cmd）
```

### foobar2000（Command-Line Decoder 组件）

解码命令：`<路径>\atrac.exe auto %s -`（输出格式选 `wav`）。`auto` 会识别容器并把
WAV 写到 stdout，正是该组件所期望的。file-type mask 填你想路由的扩展名，例如
`*.aea;*.oma`。

MiniDisc 的 ATRAC3 导出文件是 `.wav`（它们是装在 RIFF/WAVE 容器里的 ATRAC3，不是
PCM）。**不要**把 `*.wav` 加进 mask——那会把所有普通 PCM WAV 也塞给本解码器。请把
这些文件改成专用扩展名（如 `.at3`）并用 `*.at3` 匹配；`auto` 按内容识别 ATRAC3，
扩展名只作路由用。

## 验证

`cargo test` 会解码随附的原生 ground-truth 向量（`tests/vectors/*.oma`），并断言
输出与参考解码器自己的 PCM（`*.ref.pcm`）逐字节相同。此外本解码器还在一批真实音乐
的 SP/LP2/LP4 码流上与参考逐字节核对过，`SP` 路径与一个独立参考解码器逐位一致。

## 目录结构

```
src/
  gen.rs    闭式表生成器（逐位验证）
  atrac1/   SP：频谱反量化、逆变换、合成 QMF、PCM、data
  atrac3/   LP2/LP4：容器、熵解码、FFT、后旋转、增益、
            联合立体声、合成 QMF、PCM、DSP 控制器、data
```

## 许可证

Copyright (c) 2026 Kurisu Chan.

基于 GNU 通用公共许可证 v3.0 或更新版本授权
（[GPL-3.0-or-later](LICENSE)）。
