# AGENT.md — Progress Tracker & Handoff Guide (VIctory 16 GB RAM / RX 7600 XT)

> **Purpose:** Authoritative onboarding and progress tracker for AI sessions working in this repository. Read this file first in any new session before touching code or running benchmarks.

---

## 1. Mission & Target Hardware

- **Primary Goal:** Achieve **25+ real FPS without Frame Generation** (low latency) while remaining crash-free and free of multi-second stutters for both **Xbox Series S** (`1080p`) and **Xbox Series X** (`1080p -> 4K` FSR 3.1 Performance) on a **16 GB RAM** Windows PC.
- **Target Hardware (Verified Baseline):**
  - **OS:** Windows 11 Pro x64 (`Build 26300`)
  - **CPU:** AMD Ryzen 5 5600 (`6 Cores / 12 Threads`, Zen 3, AVX2)
  - **RAM & Commit:** `16 GB` physical RAM (`15.9 GB` usable) + `48–64 GB` custom pagefile (`~64 GB` commit limit; Windows WDDM hard-caps Shared GPU Memory `NON_LOCAL` at 50% of physical RAM, `~7,490 MiB`)
  - **GPU & Driver:** AMD Radeon RX 7600 XT `16 GB VRAM` (RDNA 3, ReBAR / `mapped_card_memory=true`), Adrenalin `26.11.2` (`32.0.32029.2010`)
  - **Toolchain:** Pinned Rust (`rust-toolchain.toml`), Visual Studio Build Tools (*Desktop development with C++*) + Windows SDK
  - **Runtime Data:** `%LOCALAPPDATA%\victory\` (shader/pipeline cache `cache-pareto` or configured `cache_dir` in gitignored `victory.toml`)

---

## 2. Non-Negotiable Workspace Rules

1. **NEVER `git commit` or `git push`** unless the user explicitly instructs you to.
2. **NEVER commit game files, dumps, or personal paths** (no usernames, local drive paths like `<path-to-game-dump>` in tracked files like `README.md`, `AGENT.md`, or `docs/`). Run `cargo xtask policy` after every repo edit (`0` violations required).
3. **NEVER modify `scripts/play.ps1`** — the unit test `launcher::choices::tests::the_settings_are_those_of_the_script` enforces parity between `scripts/play.ps1` and Rust defaults. Use `scripts/play-dev.ps1` and `out/Play-Wadaw*.cmd` for 16 GB / 6C12T development tuning.
4. **NEVER run `cargo` commands while `victory.exe` is running** — always check `Get-Process victory -ErrorAction SilentlyContinue` first (to avoid `.pdb` / `.exe` file locks and wasted RAM/CPU during builds).
5. **ALWAYS rebuild BOTH binaries after any Rust edit** so `diag` and `release` never go out of sync:
   - `cargo build --locked --profile diag -p victory --features diagnostics`
   - `cargo build --locked --release -p victory`
6. **PowerShell 5.1 shell syntax:** Never chain commands with `&&`. Use `; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`.
7. **Verification before reporting:** Only report numbers directly read from tool/log outputs in the current session, inspect live screenshots visually when evaluating visual changes, and verify `git status --short`.

---

## 3. Hard-Won DO-NOT-DO Pitfalls

Every item below was live-tested and caused crashes, device loss, or measurable regressions:

- **Do NOT set `VICTORY_WAIT_RESIDENT=0` globally:** Documented GPU page-fault device losses when in-flight command lists read unmapped descriptor slots (`crates/victory-gpu/src/host.rs`). Eliminate allocation churn instead of skipping residency waits.
- **Do NOT set `window_mapped_most_for` above `1,792 MiB / 1,536 MiB`:** Raising ReBAR Write-Combined BAR offload to `2,304` or `3,072 MiB` stretched world loading past the game's ~28–30s load watchdog (`Unsignaled CrossQueueBarrier: cf82834d`).
- **Do NOT enable `VICTORY_JOIN_BORROW=1`:** Reordering cross-queue submissions around `ValueWait` triggered `Unsignaled CrossQueueBarrier: cf82834d` crashes during Series S world loading (`crates/victory-gpu/src/queue/behind.rs`). Keep unset/`0`.
- **Do NOT enable `VICTORY_INPLACE=1` or `VICTORY_TABLE_TEMPLATES=1`:** `VICTORY_INPLACE=1` pins physical RAM pages on 16 GB hosts; `VICTORY_TABLE_TEMPLATES=1` caused CPU regressions in upstream tests (`scripts/play.ps1`).
- **Do NOT disable `-Stream` or starve worker pools** (`LAND/VIEW/UNDER` < `4`, `THIN/WIDE` < `8/6`): Slows texture/world loading past the title's 30s load watchdog.
- **Do NOT retain extra idle buffers under `deep_ram_pressure()` (`headroom < 256 MiB`):** Series S world transition squeezes free physical RAM to `~48–84 MiB`; extra retained pool buffers push Windows into SSD pagefile thrash past the 30s load watchdog.
- **Do NOT use Frame Generation to claim 25+ FPS:** User explicitly requires **25+ real FPS** without FrameGen latency.

---

## 4. Progress Tracker (Completed Milestones)

| Phase / Commit | Summary of Changes | Verified Results (`0 ERROR`, `0 OOM`, `release`, 80s unless noted) |
|---|---|---|
| **ReVIctory Waves 1–4** (`7bf18cf`..`6cb7519`) | Synced Waves 1–4 from ReVIctory (Audio DSP/reverb, Bink, AVX2 BCPack, FidelityFX 2.4.0 FSR 3.1/4 & FrameGen, `F1`/`F3` overlay, `-Kbm`, 100% shader translation, Renderer Ports #1/#2/#5/#6/#7, soft page table, VRAM policy) + preserved `wasapi_null.rs` & `shot.rs` + `VICTORY_COUNT_OCCLUDED=1`. | Baseline after Waves 1–4: Series X `4K` `8.80 FPS` med (`maxMs 520.6`); `-Fsr3 perf` `9.50 FPS` med; Pass 2 (`-Fsr3 perf -Quality perf -Cbv`): **`14.00 FPS` med**, `p10 9.80`, `maxMs 260.7 ms`, Shared GPU `4,819 MiB`. |
| **16 GB Hardening** (`562de6e`) | `residency.rs` (`<= 18 GiB` compact heuristics + WDDM `NON_LOCAL` hysteresis), `CardStaging::Ram`, `1,792 MiB` VRAM BAR offload, `4 MiB` grid, `256 MiB` `send::SPARE`, `128 MiB` snapshot pool. | Eliminated `0x8007000E` OOM on 16 GB hosts. |
| **Tahap A: Anti-Stutter & Memory Stability** (`8416ca0`) | `residency.rs` compact RAM thresholds `384 / 640 MiB`; `shadow.rs` `!s.mapped` sweep protection, compact non-mapped `many=1,536 MiB`, `1,792 / 1,536 MiB` BAR sweet spot, `shadow::exact()` `8 MiB` power-of-two pool with `>= 32` recycle & `critical_commit()` trim (`host.rs`); `play-dev.ps1` `JOIN_SEND`/`CLAMP_SCAN`/`INDIRECT_BATCH_WIDE` always on; added `SeriesS-MaxFPS.cmd`. | **Series S (`-Quality perf -Cbv`, `81.4s`):** `14.50` med (`p10 1.30 -> 12.40` FPS, `maxMs 1,679.4 -> 111.5 ms`), Shared `2,490 MB`, `exact()` `0.0 new + 0.6–0.8 pooled/frame`.<br>**Series X (`-Fsr3 perf -Quality perf -Cbv`, `80.4s`):** `13.60` med / `13.92` avg (`p10 11.60`, `max 18.70`, `maxMs 103.0 ms`), Shared `4,819 -> 2,564 MB`. |
| **Tahap B: Pool Churn & Queue Sharding** (`5526494`) | `host.rs` headroom-gated pools (`SPARE_BATCH_MAX=160` / `64` if `deep_ram_pressure()`, `trim_spare_chunks(16 MiB)` floor, `SPARE_UPLOADS` `16/8 MiB` power-of-two pool); `descriptor/host.rs` `64` `TextureShards`; added `SeriesS-UltraFPS.cmd` & `SeriesX-UltraFPS.cmd`. | **Series S `perf` (`81.1s`):** **`15.00`** med / `14.84` avg (`p10 13.00`, `maxMs 87.9 ms`), `tex_q 14.97 -> 2.58 ms`, batch allocs `-49.7%`.<br>**Series S `low` (`80.0s`):** **`15.60`** med (`maxMs 86.5 ms`, Shared `2,179 MB`).<br>**Series X `perf` (`81.7s`):** **`15.30`** med (`p90 18.70`, `max 18.90`, `medMs 65.2 ms`), `tex_q 8.84 -> 4.53 ms`, batch allocs `-53.6%`.<br>**Series X `low` (`80.4s`):** `13.60` med (`9.4k` denser draws; `7k–9.5k: 15.20 FPS`). |

---

## 5. Active Roadmap — Tahap C (Next Work Queue)

Live user gameplay telemetry (`Series S UltraFPS`, `-Quality low -Cbv`, `2026-11-30`) with interactive `F1` dumps proved two key facts:
- Once physical RAM is comfortable (`14.5 / 15.9 GiB`), **Series S UltraFPS already reaches `18.5–18.7 FPS` steady (`53.5 ms/frame`)** with RX 7600 XT at **`72–75%` GPU busy (`38.3–40.4 ms` -> ~25–26 FPS GPU ceiling)**.
- Moving into new areas during live play temporarily pushed `Shared GPU` up to **`4,202 MB`** (`commit 20.6 GiB`, RAM `15.7 / 15.9 GiB`), triggering **`1–4 s` `preparing: copies` SSD pagefile stalls (`max 4,093 ms`)** and `dropped 2,330–2,848` (`0 being made`) pipelines.

Prioritized next tasks for **Tahap C**:

1. **Tahap C1 — Traveling Anti-Stutter Lock (`Shared GPU` Ceiling ~3.0 GB on 16 GB RAM):**
   - Investigate why non-BAR loose windows and `shadow` host mirrors grow `Shared GPU` to `4.2 GB` when moving between map areas (`shadow.rs`, `host.rs`, `residency.rs`).
   - Tighten non-BAR mirror growth / idle window eviction above `3,072 MiB` Shared GPU or `< 1 GiB` physical free RAM **without hurting load time** (`deep_ram_pressure()` stays guarded) so RAM stays `<= 14.5 GiB` while driving/walking and SSD pagefile spikes (`1–4 s`) are eliminated.
2. **Tahap C2 — Break the CPU Wall (`~53.5 ms` -> `<= 40 ms` / `25+ Real FPS`):**
   - **`VICTORY_THIN` translation (`315–424 ms` CPU across threads, `latest 50–63 ms`, `slot lock waits 20–31 ms`):** Profile (`VICTORY_PROFILE` on freshly built `diag`) and optimize `slot lock waits`, `tables made afresh`, and per-list overhead (`crates/victory-gpu/src/list/thin.rs`, `crates/victory-gpu/src/draw.rs`, `crates/victory-gpu/src/descriptor/host.rs`).
   - **`landed flights' lists reset` (`20–31 ms/frame` for ~220 command lists):** Investigate why resetting ~220 landed command lists on helper threads takes `20–31 ms/frame` (`crates/victory-gpu/src/host.rs`) and batch/reduce per-list teardown cost.
   - **Submit/copy overhead (`33–38 ms` submit thread, `17–22 ms` copies):** Reduce remaining `new memory waited for` (`10k–13k` waits) while headroom is tight, without violating residency safety.
3. **Tahap C3 — Series S Pipeline Warm Coverage:**
   - Live Series S traveling hit `dropped 2,330–2,848` draws/frame (`0 being made`) in unvisited map areas. Run/verify a dedicated Series S `-Warm` pass against `cache-pareto` (or split Series S / Series X warm coverage if needed) so world objects render completely while traveling.

---

## 6. Key Files Map & Standard Commands

| File / Path | Role |
|---|---|
| `crates/victory-gpu/src/residency.rs` | Compact host RAM (`<= 18 GiB`, `384/640 MiB`), WDDM `NON_LOCAL` pressure/critical hysteresis, prefetch limits |
| `crates/victory-gpu/src/shadow.rs` | Buffer/loose-window mirrors, `CardStaging::Ram`, `1,792/1,536 MiB` BAR offload (`window_mapped_most_for`), `let_go_idle`, `shadow::exact()` `8 MiB` pool |
| `crates/victory-gpu/src/host.rs` | Command lists, submit/relay/reset pipeline, `deep_ram_pressure()`, `SPARE_BATCH_MAX`, `SPARE` chunk floor, `SPARE_UPLOADS` pool |
| `crates/victory-gpu/src/descriptor/host.rs` | Host descriptor heaps, `Made::lock` slot locks, `TextureShards` (`64` shards) |
| `crates/victory-gpu/src/list/thin.rs`, `draw.rs` | Multi-threaded list translation & draw/table dispatch (`VICTORY_THIN`) |
| `scripts/play-dev.ps1` | 16 GB RAM / 6C12T development launcher & `-Quality perf/low` presets |
| `scripts/play.ps1` | Upstream parity launcher — **DO NOT MODIFY** |
| `out/Play-Wadaw.cmd` & `out/Play-Wadaw-*.cmd` | Interactive menu (`1`–`10`) and single-click shortcuts |
| `docs/progress.md` | Detailed chronological benchmark log (Pass 1–34 + Waves 1–4 + Tahap A/B+) |
| `README.md` | Public repo overview, target PC specs, launcher guide, and full credits |

### Standard Verification & Build Commands (PowerShell 5.1)

```powershell
# 1. Confirm victory.exe is not running
if (Get-Process victory -ErrorAction SilentlyContinue) { Write-Error "victory.exe is running!"; exit 1 }

# 2. Unit, integration, and script-parity tests
cargo test --locked -p victory-gpu --lib residency::tests; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --locked -p victory-gpu --lib window_tests; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --locked -p victory-gpu --lib upload_bucket_rounds; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --locked -p victory --tests; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 3. Asset policy check (must print "0" violations / "ok")
cargo xtask policy; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 4. Dual build (ALWAYS keep both release and diag synced after Rust edits)
cargo build --locked --release -p victory; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build --locked --profile diag -p victory --features diagnostics; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

---

## 7. Session Start & End Checklist

- **Session Start:**
  1. Read this `AGENT.md` and the tail of `docs/progress.md`.
  2. Run `git status --short` and check timestamps of `target\release\victory.exe` and `target\diag\victory.exe` vs latest `.rs` mtime.
  3. Confirm `Get-Process victory -ErrorAction SilentlyContinue` is empty before any build/test/benchmark.
- **Session End:**
  1. If Rust code changed, confirm **both** `release` and `diag` built cleanly and tests + `cargo xtask policy` passed.
  2. Update `docs/progress.md` and Section 4/5 of this `AGENT.md` with verified numbers (only report metrics observed directly in tool output/logs).
  3. Verify `git status --short` confirms `scripts/play.ps1` is untouched and no temporary clutter was left in `out/` (and never commit/push unless explicitly asked).
