# VIctory on an RX 7600 XT (16 GB RAM / Ryzen 5 5600)

A fork of [VIctory](https://github.com/Marvisak/VIctory), a compatibility layer that runs an Xbox Series title natively on Windows from files you supply yourself. Built on [avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX) with full **Waves 1–4** integration from [ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory), this branch is hardened and tuned for **AMD RDNA 3 (Radeon RX 7600 XT 16 GB ReBAR)**, **Ryzen 5 5600 (6C/12T)**, and **16 GB system RAM** under Windows' WDDM 50% Shared GPU Memory limit (`~7,490 MiB`) without giving up visual quality.

> **This repository contains no game files, code or assets.** You need your own copy of the game. The project is not affiliated with or endorsed by the game's developer or publisher.

- [Target PC Specifications](#target-pc-specifications)
- [Status & Verified Benchmarks](#status--verified-benchmarks)
- [Requirements](#requirements)
- [Quick Start & Launchers](#quick-start--launchers)
- [What Is Different for 16 GB RAM & 6C/12T](#what-is-different-for-16-gb-ram--6c12t)
- [Input, Overlay & AMD FSR 3.1](#input-overlay--amd-fsr-31)
- [Streaming, Memory & Ray Tracing](#streaming-memory--ray-tracing)
- [Logs, Captures & Troubleshooting](#logs-captures--troubleshooting)
- [Documentation](#documentation)
- [Credits](#credits) · [License](#license)

---

## Target PC Specifications

*Verified as of 2026-11-30 on the primary test system:*

- **OS:** Windows 11 Pro x64 (`Build 26300`).
- **CPU:** AMD Ryzen 5 5600 (6 Cores / 12 Threads, Zen 3, AVX2).
- **RAM & Pagefile:** 16 GB physical RAM (`15.9 GB` usable) + 48–64 GB custom Windows pagefile (`~64 GB` commit limit; Windows WDDM hard-caps Shared GPU Memory `NON_LOCAL` at 50% of physical RAM, `~7,490 MiB`).
- **GPU & Driver:** AMD Radeon RX 7600 XT 16 GB VRAM (RDNA 3, ReBAR / `mapped_card_memory=true`), AMD Software: Adrenalin Edition `26.11.2` (`32.0.32029.2010`).
- **Toolchain:** Pinned Rust toolchain (`rust-toolchain.toml`), Visual Studio Build Tools (*Desktop development with C++*) + Windows SDK.

---

## Status & Verified Benchmarks

| Area | Status (RX 7600 XT + Ryzen 5 5600 + 16 GB RAM) |
|---|---|
| **Real Frame Rate (No FrameGen)** | **15.0–15.6 FPS** median (**17–18.9 FPS** peak) across both Xbox Series S (`1080p`) and Series X (`1080p -> 4K` FSR 3.1 Performance); menus/video at 30 FPS |
| **Frame Time & Stutter** | Multi-second pagefile stutters eliminated (`maxMs`: `1,679.4 ms -> 86.5–101.1 ms`; `medMs`: `64.2–66.9 ms`); remaining limit is CPU (`VICTORY_THIN` + `landed flights' lists reset`) |
| **Streaming** | Software page table (`-SoftPages`) + DirectStorage pacing (`-Stream`) enabled by default; clean world streaming with `0` OOM and `0` evictions |
| **Memory Footprint** | VRAM `8.3–9.9 GB`, Shared GPU (`NON_LOCAL`) kept around **`2.2–2.7 / 7.49 GB`** (`~29–36%`) via compact RAM/BAR policy |
| **Ray Tracing (`-RayTracing`)** | Supported (`-NoRayTracing` uses the ambient/reflection stand-in for much higher frame rates) |
| **FSR & FrameGen** | AMD FidelityFX SDK `2.4.0` bundled (`bin/fidelityfx-2.4.0`); FSR 3.1.6 upscaling & HUDless Frame Generation supported (FSR 4 requires RDNA 4) |
| **Shaders & Audio** | 100% shader translation + Audio DSP (music, effects, TV/phone-call speakers, convolution reverb) + Bink + AVX2 BCPack |
| **Overlay & Input** | In-game menu (`F1`), performance HUD (`F3`), lighting tweaks (`F6`–`F9`), XInput gamepad + `-Kbm` native GTA KBM mode (`F2` / `` ` ``) |

### Live Gameplay Benchmarks (`release`, 80s In-World, No FrameGen)

All runs below are logged in-world (`>= 3,000` draws/frame) with `-Panel -NoRayTracing -Cbv` (`0 ERROR`, `0 OOM`, visually verified screenshots; full chronological history in [docs/progress.md](docs/progress.md)):

| Profile | Avg Draws | FPS Med / Avg | `p10` / `p90` / `maxFPS` | Frame Time (`med` / `max`) | VRAM Max | Shared GPU Max (`7,490 MiB`) | Notes |
|---|---|---|---|---|---|---|---|
| **Series S Tahap A** (`-Quality perf -Cbv`) | `8,151` | `14.50` / `14.38` | `12.40` / `17.40` / `17.90` | `68.7` / `111.5 ms` | `8,318 MB` | `2,490 MB` (`33.2%`) | Eliminated `1,679 ms` copy freeze; `shadow::exact` pooled (`0.0 new + 0.6–0.8 pooled/frame`) |
| **Series S Tahap B** (`-Quality perf -Cbv`) | `8,339` | **`15.00`** / `14.84` | **`13.00`** / `17.00` / `17.10` | `66.9` / **`87.9 ms`** | `8,592 MB` | `2,698 MB` (`36.0%`) | `64` texture-queue shards (`tex_q 14.97 -> 2.58 ms`), batch allocs `-49.7%`, `physFreeMin 131 MiB` |
| **Series S Tahap B** (`-Quality low -Cbv`, Ultra-FPS) | `8,088` | **`15.60`** / `14.89` | `12.00` / **`17.80`** / **`17.90`** | **`64.2`** / **`86.5 ms`** | `8,631 MB` | **`2,179 MB`** (`29.1%`) | Clean visuals, `4k–7k 17.55 FPS`, `waitMem 13k -> 8k`, `landReset 21.5 ms` |
| **Series X Tahap A** (`-Fsr3 performance -Quality perf -Cbv`) | `7,939` | `13.60` / `13.92` | `11.60` / `16.80` / `18.70` | `73.6` / `103.0 ms` | `9,631 MB` | `2,564 MB` (`34.2%`) | Shared GPU halved vs `4,819 MiB`; `physFreeMin 305 MiB` |
| **Series X Tahap B** (`-Fsr3 performance -Quality perf -Cbv`) | `7,989` | **`15.30`** / `14.82` | **`12.60`** / **`18.70`** / **`18.90`** | **`65.2`** / **`101.1 ms`** | `9,925 MB` | `2,605 MB` (`34.8%`) | `+12.5%` medFPS; `tex_q 8.84 -> 4.53 ms`, batch allocs `-53.6%`, `landReset 30.2 ms` |
| **Series X Tahap B** (`-Fsr3 performance -Quality low -Cbv`, Ultra-FPS) | `9,406` | `13.60` / `13.19` | `9.90` / `17.40` / `17.70` | `73.4` / `153.4 ms` | `9,772 MB` | `2,509 MB` (`33.5%`) | Clean visuals on denser autonomous walk (`9.4k` avg draws; `7k–9.5k: 15.20 FPS`), `tex_q 2.84 ms` |

**Known issues:**

- Real CPU-bound frame rate on Ryzen 5 5600 (`6C/12T`) is currently ~15–19 FPS without FrameGen (`VICTORY_THIN` translation + `slot lock waits` and `landed flights' lists reset` remain the primary CPU targets toward 25+ real FPS).
- First run of a new build or GPU driver stutters until pipelines are warmed (`-Warm` / *Warm used*).
- Single-frame ray tracing (`-RayTracing`) costs roughly half the frame rate.
- Upstream known visual quirks (occasional brief texture gray swap, single-frame prop flicker, car paint darkness at certain angles, cutscene lip-sync) are tracked with ReVIctory.

---

## Requirements

- **OS & CPU:** Windows 10 or 11 x64, AVX2-capable CPU (tuned for **6C/12T** Ryzen 5 5600 and above).
- **RAM:** **16 GB RAM minimum** paired with a **48–64 GB custom Windows pagefile** so commit headroom stays safe (`32–64 GB` RAM recommended for unpressured headroom).
- **GPU:** Direct3D 12 GPU with Shader Model 6.6 and mesh shaders. Verified on **Radeon RX 7600 XT 16 GB** (RDNA 3 with ReBAR).
- **Build tools:** [Rust](https://rustup.rs/) (version pinned in `rust-toolchain.toml`) and MSVC Build Tools (*Desktop development with C++*).
- **Game files:** Your own Xbox Series dump (must supply `game_scarlett_master.exe` and data files externally).

---

## Quick Start & Launchers

1. **Clone & configure:**

   ```powershell
   git clone https://github.com/giritsu/kiwkiw-cihuy.git
   cd kiwkiw-cihuy
   copy victory.example.toml victory.toml
   ```

   Edit `victory.toml` and set `[paths].game_dir` to your game folder, keeping `cache_dir` and `data_dir` **outside** this repository (default `%LOCALAPPDATA%\victory`).

2. **Build** from a normal (non-Administrator) PowerShell terminal so the AMD driver shader cache stays consistent:

   ```powershell
   # Fast release build:
   cargo build --locked --release -p victory

   # Optional diagnostics build (detailed frame counters & telemetry):
   cargo build --locked --profile diag -p victory --features diagnostics
   ```

3. **Translate shaders & warm pipelines** (first run, or after shader-translator / GPU-driver updates):

   ```powershell
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Shaders
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Warm
   ```

4. **Play using `scripts\play-dev.ps1`** (tailored for 16 GB RAM / 6C12T; `scripts\play.ps1` and the GUI launcher remain aligned with upstream parity):

   ```powershell
   # Series X — Highest Real FPS (FSR 3.1 Performance + Perf Quality + CBV, no FrameGen):
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-x -Panel -NoRayTracing -Fsr3 performance -Quality perf -Cbv

   # Series S — Highest Real FPS (1080p + Perf Quality + CBV, no FrameGen):
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-s -Panel -NoRayTracing -Quality perf -Cbv

   # Series S / Series X — Ultra-FPS (-Quality low + CBV):
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-s -Panel -NoRayTracing -Quality low -Cbv
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-x -Panel -NoRayTracing -Fsr3 performance -Quality low -Cbv

   # Series X — FSR 3.1 Performance + Frame Generation (smoother output, +1 frame latency):
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-x -Panel -NoRayTracing -Fsr3 performance -FrameGen -Quality perf -Cbv

   # Series X — Ray Tracing ON or Safe Mode troubleshooting:
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build release -Console series-x -Panel -RayTracing
   .\scripts\play-dev.ps1 -GameDir "<path-to-game-dump>" -Build diag -Console series-x -Safe
   ```

5. **Ready-to-run Windows shortcuts** in `out/` (interactive menu + single-click presets):
   - `out\Play-Wadaw.cmd` — Interactive mode selector (`1`–`10`).
   - `out\Play-Wadaw-Release-MaxFPS.cmd` — Series X (`-Fsr3 performance -Quality perf -Cbv`, no FrameGen).
   - `out\Play-Wadaw-Release-SeriesX-UltraFPS.cmd` — Series X (`-Fsr3 performance -Quality low -Cbv`, no FrameGen).
   - `out\Play-Wadaw-Release-SeriesS-MaxFPS.cmd` — Series S (`-Quality perf -Cbv`, no FrameGen).
   - `out\Play-Wadaw-Release-SeriesS-UltraFPS.cmd` — Series S (`-Quality low -Cbv`, no FrameGen).
   - `out\Play-Wadaw-Release-FSR3-Perf-FG.cmd` — Series X FSR 3.1 Performance + Perf Quality + CBV + FrameGen.
   - `out\Play-Wadaw-Release-NoRT.cmd`, `Play-Wadaw-Release-NoRT-Scale05.cmd`, `Play-Wadaw-Release-RT.cmd`.
   - `out\Play-Wadaw-Diag-NoRT.cmd`, `out\Play-Wadaw-Diag-SeriesS.cmd` — Diagnostics telemetry builds.

---

## What Is Different for 16 GB RAM & 6C/12T

In addition to upstream ReVIctory Waves 1–4 and the 7900 XTX submit pipeline, this fork includes specific tuning for **16 GB RAM + RX 7600 XT + Ryzen 5 5600**:

- **Compact RAM & WDDM `NON_LOCAL` Residency (`residency.rs`):** Auto-activates compact host-RAM heuristics (`<= 18 GiB`) with **`384 MiB` enter / `640 MiB` recover** thresholds, WDDM Shared GPU pressure/critical hysteresis, and tighter compact prefetch caps (`32` / `8 MiB`).
- **BAR Offload Sweet Spot & Protected Idle Sweep (`shadow.rs`):** Uses `CardStaging::Ram`, `1,792 MiB / 1,536 MiB` ReBAR BAR offload (`window_mapped_most_for` calibrated to clear the title's ~30s load watchdog on both Series X & S), `1,536 MiB` compact non-mapped cap, and `!s.mapped` protection in `let_go_idle`.
- **`shadow::exact()` Buffer Pool (`shadow.rs`, `host.rs`):** `8 MiB` power-of-two (`4 KiB–256 KiB`) pooled buffer reuse with immediate `>= 32` frame recycling and `critical_commit()` trimming, eliminating multi-second per-frame `shadow::exact` stalls.
- **Headroom-Gated Pools (`host.rs`):** `SPARE_BATCH_MAX=160` (`64` under `deep_ram_pressure() < 256 MiB`, `32` under `commit::low()`), `trim_spare_chunks(16 MiB)` working-set floor during normal pressure, and `SPARE_UPLOADS` (`4 KiB–4 MiB`, `16 MiB` / `8 MiB` pool) drained when `< 256 MiB` to protect loading memory transitions.
- **64-Shard Texture Queue (`descriptor/host.rs`):** Expands `TextureShards` from `16` to `64` shards, slashing `VICTORY_THIN` `texture queue lock waits`.
- **6C/12T Threading & Renderer Defaults (`scripts/play-dev.ps1`):** `VICTORY_THIN_THREADS=8`, `VICTORY_WIDE_THREADS=6`, `LAND/VIEW/UNDER_THREADS=4`, `-SoftPages` + `-Stream` default ON, `VICTORY_INDIRECT_BATCH_WIDE=1`, `VICTORY_CLAMP_SCAN=1`, `VICTORY_JOIN_SEND=1`, and opt-in `-Cbv` (Renderer Port #5). `VICTORY_INPLACE` and `VICTORY_TABLE_TEMPLATES` stay `0` on 16 GB RAM hosts.

---

## Input, Overlay & AMD FSR 3.1

- **`F3` HUD & `F1` Menu:** Live FPS, frame-time percentiles, GPU busy, submit latency, VRAM budget warning, late command lists, runtime quality tweaks (*Game Settings*), indirect lighting (`F6`/`F7`/`F8`/`F9`), and pacing controls saved to `%LOCALAPPDATA%\victory\overlay.txt`.
- **Gamepad & Keyboard:** Supports XInput controllers (`0–3` with rumble) and GTA native KBM mode (`-Kbm` / `VICTORY_KBM_GTA=1`, `F2` or `` ` `` toggles mouse look). Stand-in pad keys: `W/A/S/D` (Left Stick), `I/J/K/L` (Right Stick), Arrow keys (D-Pad), `Enter/Backspace/X/Y` (`A/B/X/Y`), `Q/E` (`LB/RB`), `Z/C` (`LT/RT`), `F/H` (`L3/R3`), `Esc/Tab` (`Menu/View`).
- **AMD FidelityFX 2.4.0:** Uses signed DLLs in `bin\fidelityfx-2.4.0` (`quality` `1440p -> 4K`, `balanced` `1270p -> 4K`, `performance` `1080p -> 4K`). Frame generation (`-FrameGen`) keeps the HUD out of interpolation (`VICTORY_FRAMEGEN_HUDLESS=1`) and adds ~1 frame of latency.

---

## Streaming, Memory & Ray Tracing

- **Software Page Table (`-SoftPages`, default ON):** Tracks 64 KiB Xbox streaming remaps in a software table instead of burning up to 2 ms per Windows kernel remap call; `-NoSoftPages` falls back to the older streaming path.
- **GPU Residency Policy (`VICTORY_VRAM_POLICY=1`):** Targets <=85% VRAM eviction threshold with a load gap up to 93%, drops detail levels temporarily under high card pressure, evacuates/repacks half-empty texture blocks, and displays a neutral gray stand-in rather than stale/corrupted textures.
- **Ray Tracing vs Stand-in (`-RayTracing` vs `-NoRayTracing`):** Direct RT rebuilds/traverses console BLAS/TLAS inside the layer; `-NoRayTracing` activates the ambient & reflection stand-ins (`VICTORY_AMBIENT`, `VICTORY_REFLECT_STANDIN`) for higher FPS.

---

## Logs, Captures & Troubleshooting

- **Run logs (`-Log` / `-LogFile`):** `%LOCALAPPDATA%\victory\logs\` (and `%LOCALAPPDATA%\victory\verify-logs\` for automated harness runs).
- **Crashes & hang dumps:** `%LOCALAPPDATA%\victory\data\<title id>\crashes.log` and `dumps\`.
- **Caches:** Pre-translated shaders and driver pipelines live in `cache_dir` (`%LOCALAPPDATA%\victory\cache*` or `VICTORY_CACHE_DIR`).
- **Safety checks:** Ensure no previous `victory.exe` process is running, close heavy browser/overlay apps before playing, and run from a non-elevated PowerShell session. Try `-Safe` or `-NoSoftPages` if troubleshooting regressions.

---

## Documentation

| File | About |
|---|---|
| [docs/progress.md](docs/progress.md) | Complete RX 7600 XT + 16 GB RAM optimization log, ReVIctory integration & Tahap A/B benchmarks |
| [docs/findings.md](docs/findings.md) | Performance architecture findings |
| [docs/architecture.md](docs/architecture.md) | Crate architecture |
| [docs/streaming-paths.md](docs/streaming-paths.md) | Software page table vs fallback streaming paths |
| [docs/xbox-api-notes.md](docs/xbox-api-notes.md) | GDK API audits, page table invariant, VRAM residency |
| [docs/replay.md](docs/replay.md) | Frame recording and pixel-level replay |
| [docs/card-time.md](docs/card-time.md) | GPU frame timing breakdown |
| [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md), [docs/ray-tracing-cost.md](docs/ray-tracing-cost.md) | Ray tracing implementation & cost |
| [docs/shader-status.md](docs/shader-status.md) | Shader translation coverage |
| [docs/README-fxceless.md](docs/README-fxceless.md) | Upstream CLI commands and debugging switches |
| [docs/asset-policy.md](docs/asset-policy.md) | Repository asset & commit policy (`cargo xtask policy`) |

---

## Credits

This project is built on top of the open-source VIctory ecosystem and the contributors who made it possible:

- **[VIctory](https://github.com/Marvisak/VIctory)** by **Marvisak** and contributors: the Xbox loader, HLE runtime services, Direct3D 12 backend, and RDNA 2 -> DXIL shader recompiler.
- **[ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory)**: source of Waves 1–4 integrated here (full Audio DSP/reverb, Bink, AVX2 BCPack, FidelityFX SDK 2.4.0 FSR 3.1/4 & HUDless FrameGen, `F1`/`F3` overlay, `-Kbm` input, 100% shader translation, Renderer Ports #1/#2/#5/#6/#7, VRAM/commit policy, software page table).
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: AMD RDNA 3 optimization base and parallel submit/thin-list pipeline.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**: foundational fork and community PRs it carries.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: ray tracing fixes, cube gradients, sparse textures, title profile, and PC FidelityFX bridge.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**: indirect ambient light stand-in idea, pipeline workers, and contributions by **romainhedouin**.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**.
- **[myokex/victory-amd](https://github.com/myokex/victory-amd)**: write-guard tracking across all views of a page (with **Spexivus**, **joroyt**, and **tightfall**), and **Joshua Odom**'s title memory read helpers.
- **Geckomacabre** and **cxy0072019-sketch**: GPU texture read-back work.
- **[AMD FidelityFX SDK 2.4.0](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/tree/v2.4.0/Kits/FidelityFX/signedbin)** (MIT License): FidelityFX loader, upscaler, and frame-generation binaries.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only): referenced upstream to understand title behavior under another compatibility layer (no XCL code is included here).
- Upstream fork and 16 GB RAM / RX 7600 XT optimization sessions were developed with AI coding assistance ([Claude Code](https://claude.com/claude-code) upstream, and Google Antigravity in this fork).

---

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); exceptions are documented in [docs/asset-policy.md](docs/asset-policy.md).
