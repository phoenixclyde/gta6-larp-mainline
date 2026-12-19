# Backport backlog — good ideas from other projects → our mainline

Status values: `candidate` (not verified) · `test-first` (try as config/env before code) · `port-wip` · `ported` · `rejected` (with reason).
Every backport must be GPL-compatible, attributed here, one commit per change, one test car per change.

Base: upstream `6213361c` (upstream main has since moved to `08d3ea9956`; local base is 68 commits behind as of 2026-12-20 02:55 — rebase pending) + our 2 commits (see `MAINLINE.md`). Test rig: i7-12700K · 64 GB · RX 9070 XT 16 GB (RDNA4) · Adrenalin 32.0.32031.5009 (measured 12-20; older notes said 2010) · JMGO 3840x2160@120.

---

## B-001 · COMMITTED_TRIANGLE_HIT ray-query guard — already 80% in our tree (test via env first!)

**Source**: skuza-oss/vodka **v0.8.0** (2026-12-19 04:17Z) release notes (fetched, verbatim):
> "Guard all DXR committed-triangle ray-query getters behind `COMMITTED_TRIANGLE_HIT` in both the shader translator (slashkeyvalue via `vodka-rdna` / @ddxsuperman, ported by FrancescoGrazioso in #2060) and across all 13 affected replacement compute shaders (38 sites, expanded from Vados2343 #3699 and LiquidChrist's RGD analysis) to prevent AMD RDNA 4 ray-query GPU hangs and device losses."
> Official test on **RX 9070 XT 16 GB + R7 7700** (1440p Series X, FSR Native AA + FSR FG 2x, HDR on, BVH Ultra): 45-minute heavy city driving & combat — 0 crashes, 0 hangs, 0 device removal, peak VRAM 13.1 / 14.1 GB.

**Our state (verified on `6213361c` and on `82da929b`)**:
- The same mechanism already exists: `INTEL_COMMITTED_GUARD` bit of `intel_forms()` (`crates/larp-shader/src/emit/lower.rs`), default **on only on Intel/Windows**; the translator guards inline-ray-query `Committed*` getters in hit-only blocks (`crates/larp-shader/src/emit/rayquery.rs`); **20** replacement compute shaders carry `#ifdef LARP_COMMITTED_GUARD` (618 getter occurrences).
- `LARP_COMMITTED_GUARD=1` **forces it on any host, AMD included** (`intel_form_asked` accepts `"1"` regardless of vendor; verified in code) — **no code port needed to try it**.
- VODKA PR #3699's 8 shader files (`3592426e…`, `36f04a4e…`, `3d121c93…`, `9ac4b1d1…`, `a74a0746…`, `aeb93e08…`, `b58eb3ca…`, `f22a76fc…`) are **already guarded** in our tree.
- **Gap**: **34** compute shaders with committed getters have **no** `LARP_COMMITTED_GUARD` in our tree (`08e50a38…`, `0f9382de…`, `0fa0a1fc…`, `221925bf…`, `22f3f0f7…`, `381ef164…`, `41d94341…`, `43ce3255…`, `47c46db3…`, `4e816e1e…`, `534b3645…`, `645f9200…`, `693d1d78…`, `6d7fe774…`, `7ec122fc…`, `81378347…`, `881646f6…`, `8e5d070d…`, `9701445d…`, `9ad35778…`, `a41f0b55…`, `a96bb7e1…`, `b1e1f8b5…`, `be1e7049…`, `c2d3fdef…`, `c44697c4…`, `ca91c139…`, `caf96a32…`, `d50c03da…`, `d5f6125b…`, `e8c96235…`, `e9c39e7e…`, `f656e96a…`, `f76abe01…`). VODKA 0.8.0's "13 affected" is presumably a subset of these.

**Action**:
1. `test-first`: run a Phase-1 car with `LARP_COMMITTED_GUARD=1` (shader cache key changes → first start re-translates/rebuilds; expect a longer first load). Gate: ≥35 min in world, no `0x887A0006`/`0x141`.
2. If partial: diff VODKA v0.7.7…v0.8.0 for the 13 shaders and port the guard (mechanical `#ifdef LARP_COMMITTED_GUARD` blocks) into the relevant files of our 34. Also compare VODKA PR #2060's `rayquery.rs`/`bitcode.rs` changes with ours (ours already branches on `committed_guard()`; may need nothing).
3. Also note VODKA PR #3699's non-shader part (`rt.rs`: name pending bottom levels; tests: `v072_cache_compat.rs`) — evaluate separately; unrelated to guard.

**Priority**: high (directly targets our 19:18 hang class). **Risk**: shader cache rebuild only; guard is a control-flow change inside replacement shaders.

**2026-12-20 update**: `LARP_COMMITTED_GUARD=1`（叠加 `texture_detail=1 level down` 消 0x139 显存压力）已被 P1-2c 验证：世界内 ≥35min（CSV 204 个世界样、median 29.7fps、scene_break 8、无故障；约 00:42→01:17+，进程活到 01:37:37 被误停）⇒ env 路线成立、不必先移植。34 个未守卫 compute shader 缺口仍在（只有要默认生效或再挂起/DRED 指向 ray-query 时才补）；VODKA v1.5.0-pre.1 / PR #363 也带 "stability fixes" 待看。

---

## B-002 · vodka-rdna #349 — ray-query hit read only behind hit test in 12 built-in shaders

**Source**: VGLALALA/vodka-rdna **v1.4.2** (2026-12-19 03:04Z) notes (fetched): "Ray-query hit data read only behind the hit test in twelve replacement shaders, which could end the device on RDNA 4. They are built into `vodka.exe` … (#349)". Its README quotes LiquidChrist: on RX 9070 XT, 14 of 100 world loads lost with stock shaders, none of 100 with two of them guarded.
**Relation**: likely a rebuild/rebrand of the same guard as B-001 (its release also ports the translator guard from vodka-rdna #323 per VODKA 0.8.0 notes). Evaluate whether it adds any shader beyond our 20 guarded / VODKA's 13 when we do the B-001 diff.

**2026-12-20 update**: vodka-rdna **v1.5.0-pre.1** (12-19 17:55Z, PR #363) merges upstream VODKA 0.8.x launcher/overlays + weather/shader/memory/stability fixes; translator changed → shader/pipeline cache rebuilt once. Also in digest: `4501acc702` "Merge the VRAM leak fixes", `55445547bd` traces off accel structures not submitted, `802c39c009` map streamed geometry 2MiB chunks/8MiB heaps on tight cards, `09c65b1a0a` 2MiB RT slabs on tight cards, `e8b3277ff1` retire freed view slots in two phases. → candidate set for triage (not yet evaluated in our tree).

## B-003 · BedLarp (sanzaru-js, "larp-amd 4.6 tuned for AMD RX 9000") — shader switches + FG async queue

**Source**: https://github.com/sanzaru-js/BedLarp (README). Claims on RX 9070 XT (4K, FSR balanced): "shader switches give DXIL −9.7 % and about **+6 % fps**"; also "Crash while the shaders are built (RX 9000, `amdxc64.dll`) fixed in 4.6".
Items to evaluate (most are env-switch style on its larp-amd base):
- translator switches `LARP_ADDR_FOLD`, `LARP_SHADER_OPT` bits, `LARP_RDNA_FLOAT=15`, `LARP_F16_HOST` (off by default)
- `LARP_FG_ASYNC=1` — FSR FG on its own compute queue
- held presents locked to 30 fps grid; CPU dedup / mimalloc / BCPack AVX2
**Our action**: read its README/diff; pick only low-risk switches that map to our tree (our shader translator is newer/different; test each). **Priority**: medium (fps/quality). **Status**: candidate.

## B-004 · VODKA / vodka-rdna small wins

- **draw-record pool 20,000 → 40,000** (vodka-rdna v1.4.2 #349: "A full draw-record pool no longer crashes the game: 40,000 records instead of 20,000 (`LARP_RECORD_POOL=0` keeps the game's)"). Our tree uses `LARP_RECORD_POOL_MB` (default 1024 in `larp-gpu/src/passrec.rs`) — check whether our equivalent limit can hit the same crash; evaluate raising it. **Status**: candidate.
- **XeSS FG 3x/4x on AMD** (vodka-rdna, needs Intel `libxess_fg.dll` 1.3.1.78 + xeunlock memory patch + xepacing; switches `LARP_XESS_MFG_UNLOCK=0`, `LARP_XESS_FG_PACING=0`). We have FSR FG 2x + MVFG up to 6x already; XeFG is an optional third path. **Status**: candidate, low priority, requires third-party DLL not shipped.
- **DLSS 5 neural rendering on AMD** (vodka-rdna pre.4, separate nr package; experimental). **Status**: watch only (experimental, separate native blob; not for mainline yet).
- **FSR version option** (vodka-rdna): ours already has `LARP_FSR_VERSION` + `LARP_FSR_FG_VERSION`. **done** (upstream).
- **2026-12-20 evidence**: **Jaxe v2026.12.19.1** (`8314f0430e`, PR #345) "fix(gpu): prevent null writes when the draw record pool fills" — two workers compete for the last free record, null write at `+0x4f3fc13`; pool 20,000→40,000 on Series X/S builds (credits VODKA #3802). Directly maps to our `LARP_RECORD_POOL_MB` (default 1024 in `crates/larp-gpu/src/passrec.rs`) — evaluate whether our equivalent can hit the same crash, then port or raise. **Status**: candidate (elevated within B-004). **2026-12-20 03:2x 更新**：上游 main `5617766a`（#371）已把 48-byte record pool 扩到 40k 并 guard overflow——本轮 D-012 rebase 到 `08d3ea9956` 已随基线纳入，此子项无需另行 backport（保留为已到位证据）；Jaxe #345 其余差异继续观察。

## B-005 · tequila (recompdev) — CPU scheduling / pacing

**Source**: https://github.com/recompdev/tequila (v0.4.3, 12-19 03:27Z; VODKA-based, NVIDIA-leaning). Items possibly interesting for i7-12700K (hybrid P/E):
- "HybridAuto P/E-core scheduling, spin-then-yield locks, tuned thin workers"; 8 recording workers on 16+ threads; "fixed Reflex / FSR FG / XeFG frame-cap & VSync pacing"; WDDM paging-stall watchdog.
- "gated NVIDIA-only paths cleanly for AMD Radeon and Intel Arc GPUs" — no RDNA4-specific fix.
**Our action**: check which are already in our newer main (`LARP_SUBRENDER_WORKERS`, priority code in `hle`), and whether any FSR-FG pacing fix is missing upstream. **Status**: candidate, low-medium.

## B-006 · larp-more-better (LMB) — visual fixes + build/perf ideas

**Source**: `github.com/larp-more-better/larp-more-better` (★864; v0.7.0-hotfix2 pre 12-18 10:43Z; stable v0.6.3 12-16 23:01Z; upstream `git.gtahub.st/cuddlyblanket/larp-frontier`). Referenced by vodka-rdna 1.4.2 ("visual-quality fixes from larp-more-better v0.6.3: shadow comparison samplers compare again, less texture shimmer, held settings that caused glowing hair, white fog outdoors, vanishing trees and blocky lamp tiles (`LARP_ULTRA_HOLDS=0`), hair tile shadows, water ghosting and fog fixes") and VODKA 0.8.0.
**Other ideas**: Fat-LTO + PGO dual-arch build (`larp.exe` x86-64-v3 + `larp-znver5.exe`), "RT pool −42%", hotfix via drop-in zip without recompiling shaders, `lmb.toml` + F10/F9 settings, Native Graphics tab.
**Our action**: check whether main already has the visual fixes (grep / release notes); if not, evaluate port (GPL-3.0). Build tricks: PGO/LTO we can adopt in our build pipeline. **Status**: candidate (quality/perf).

## B-007 · VODKA 0.8.0 other items

- PS5 Pro preset, 120 fps cap, F9 showing real FPS alongside displayed when FG active. Check our `settings.rs` frame-rate choices (our tree currently exposes 15/20/25/30/40/60 in F10; `LARP_FRAME_RATE` env accepts 1..1000 — verify whether 120 via env works on main 6213361c). **Status**: candidate (UX, low risk).
- `LARP_COPY_ENHANCED_BARRIER` (skip COPY-queue GLOBAL enhanced barrier on AMD) — **already in our base (6213361c, from #2593)**. **done**.
- #6475 shadow query helpers / #3624 FSR 2x pacing via FidelityFX swapchain — **already in base**. **done**.

---

## B-008 · ReVive (VictoryX-dev) — copy-queue reorder (+8–12 % fps) & PSO cache ideas

**Source**: `github.com/VictoryX-dev/Revive` (original VictoryX line; AMD-first; Tauri launcher; pre-releases on merge). From its README (found 12-19): it found that putting the copy queue behind the host queue caused streaming hitches; default changed to unordered copies (`VICTORYX_PIECES_COPY_UNORDERED`) — A/B average frame **+8–12 %**; LZ4 pack of PSO cache (`VICBLOB2`); `IoRing` DirectStorage.
**Our action**: compare with our `larp-gpu` copy/submission path (we already have `LARP_OPT_COPY_BATCH=0` on AMD for 0x887A0006 + #2593 barrier skip). The idea = submission ordering/queueing of copy work; read its README/diff to see whether the gain is from ordering or async compute; test as one variable (perf car) after stability. **Priority**: medium-high (fps, independent of ray-query guard). **Status**: candidate.

## B-009 · Jaxe (JaxeMaster) — AMD RX 6000+ layer with versioned launcher

**Source**: `github.com/JaxeMaster/Jaxe` (★72; v2026.12.18.7 12-18 07:05Z; manager MrEikka; mirrors `git.gtahub.st/MrEikka/jaxe`). Layer for AMD RX 6000+; version switch + rollback launcher, per-install `jaxe.ini`, shared saves, FasterMP (ex-SixM) multiplayer component; VODKA 0.7.7 credits MrEikka/jaxe (fixes flowed in via ByBogdy).
**Our action**: scan its changelog for AMD-specific fixes not yet in larpcity main (shader switches / memory). Low priority compared to B-001; keep watched in `upstream-status.md` (**added**). **Status**: candidate.

## B-010 · XSEmu / other runners (watch only)

`zortos293/XSEmu` (★1,694) translates Xbox Series shader machine code → HLSL → DXIL; generic Xbox GDK runner, GTA6 only reaches "world without lighting". Not a source of GTA6-specific fixes for us; **watch only** (added to watcher).

---

## What we already have (no backport needed)

| Upstream | Commit | What |
|---|---|---|
| larpcity main | `LARP_COPY_ENHANCED_BARRIER` (#2593) | AMD native Windows defaults skip the COPY-queue GLOBAL enhanced barrier (triggers `0x887A0006` on SDMA) |
| larpcity main | `LARP_HEAP_FIRST_LANE`, `LARP_NO_LIVE_QUADS`, `LARP_LOOP_EXIT`, `LARP_JOIN_EDGES`, `LARP_COMPILER_GUARD` | AMD Windows shader/compiler stability defaults (as AMD package `82da929b`) |
| larpcity main | `LARP_COMMITTED_GUARD` (Intel form, env-forceable) | committed-triangle ray-query guard (translator + 20 compute shaders) — B-001 |
| larpcity main | `LARP_FSR_VERSION`, `LARP_FSR_FG_VERSION`, `LARP_FRAME_GENERATOR=fsr/mvfg`, MVFG 2x–6x, `LARP_FRAME_RATE` 1..1000 | upscaler / frame-gen knobs |

---

## 2026-12-20 初次提交级扫描（`thirdparty_watch.py`；全部 untriaged，供逐条核等价/立项）

- 范围：13 个 commit-tracked repo（core 7 + extended 6，均 GPL-3.0；`XSEmu` 只跟 release）。**2026-12-20 02:55 审计更正**：初扫（02:19）每仓只取 `per_page=50` 一页，vodka / vodka-rdna / tequila 被静默截断，152 条低估约 4 倍；加分布式分页（per_page=100 翻页）并改为失败不前进 head 后重扫（window = 12-16T18:19:17Z 起，不是 12-18），共 **622** 个代码 commit：vodka 128、vodka-rdna 185、tequila 256、LMB 2、Jaxe 23、wizardslop 1、Allan 5、sixseven 10、PANDIK 1、Aetos 11；Revive/BedLarp/LumeGX 窗口内 0。全量清单：`mainline/thirdparty-commits.md`；旧 152 条 digest 存档 `albus/thirdparty-digest-prefix-audit-20261220.md`。**规则**：先看我们树里是否已有等价实现，再进 `BACKPORTS.md`（源 repo+SHA、目标文件、风险、一车验证）。
- **VODKA（v0.8.0/0.8.1 之后；128 条，初扫 37 条中的重点）**：`be442fa838` skip registry lock on untracked descriptor teardowns (#4088)；`d3491718be` pipeline workers for a warm startup queue；`b86717595c` reuse refresh scratch lists & hash shadow ranges w/o SipHash (#4270)；`03bb7da03c` keep concurrent GPU failures from cutting off DRED logging；`166e067792` collect DRED once on generic device removal & FG fence loss；`0ed001f0bd` flush pending barriers before recording indirect clamps；`9eaebdc8d4` split oversized trail/scattering dispatches (#4224)；`65c272daeb` repair incomplete streamed textures on a complete 2D read (#4020)；`e4cf540288` comparison sampler mip bias (#4160)；`8f400a64e1` preserve unused descriptor ranges across bundle refills (#4007)；`c21b51c3bb` shared pager slots out of reuse during storage writes；`7fc1ea06e3` subrender mirror filter weights (#3543)。
- **vodka-rdna v1.5.0-pre.1（185 条）**：`4501acc702` VRAM leak fixes；`55445547bd` traces off accel structures not submitted；`802c39c009` 2MiB streamed geometry / 8MiB heaps on tight cards；`09c65b1a0a` 2MiB RT slabs；`e8b3277ff1` retire freed view slots in two phases；`56eaa08019` R11G11B10 alias-pool；`08c8d0488e` port shader fixes from VODKA 0.8.x。
- **tequila 0.4.3（256 条）**：`0adef6b614` inherent job-system hooks off while ASI mods loaded；`e3a51c1a04` NPC fade flicker / cap pipeline workers open world；`d1ddaed761` flush pending enhanced barriers before indirect clamp；`b96613af87` bounded OOM commit give-back with retry；`33d96071be` LMB 64KiB radix page table port；`e39ba54c36` faint quad fades。
- **Jaxe（23 条）**：`8314f0430e` draw-record pool null write / 20k→40k（见 B-004）；`9b38aa30a8` v2026.12.18.17；`e47f7f98da` v2026.12.18.15。
- **extended 6**：Allan `b31fca6d32`（v60 LMB v0.6.3 compiler + WDDM spill guard）、`a1ad7038ca`（sky/volumetric flicker & NaN）；sixseven `5b1a1ac471`（reject removed fences before skipping deps）、`77f384b55d`（retire depth descriptors safely and verify GPU progress）、`edd7fdb1f0`（keep diagnostic paths out of pipeline keys）；Aetos `6554881416`（experimental frame pacing & heavy pipeline admission）、`1e85539c83`（Vodka shader safety & GPU stability ports）；wizardslop `5ec975fd09`（LARPSLOP 0.7.3）；PANDIK `67f740c639`（v2.2 VRAM/RAM/RT savings）；LumeGX-RDNA1 近 2 条为 CI/清理（code 0）。
- 跟踪方式：`thirdparty_watch.py`（每次现有每日 watch 自动刷 digest；新项目随时 `--add owner/repo`）；**不另建定时发现任务**。
