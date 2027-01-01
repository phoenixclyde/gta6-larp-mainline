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

**2026-12-20 T-015 triage note**: 实算 21 个 `*.compute.hlsl` 含 `LARP_COMMITTED_GUARD`；宽正则 39 个带 `Committed*` getter 未守卫（窄口径 34 缺口仍在）；VODKA 0.8.1 / vodka-rdna v1.5.0-pre.1 **不填补**该缺口。34 缺口优先级降为 P3（仅默认开启或再挂起/DRED 指向 ray-query 时补）。

## B-002 · vodka-rdna #349 — ray-query hit read only behind hit test in 12 built-in shaders

**Source**: VGLALALA/vodka-rdna **v1.4.2** (2026-12-19 03:04Z) notes (fetched): "Ray-query hit data read only behind the hit test in twelve replacement shaders, which could end the device on RDNA 4. They are built into `vodka.exe` … (#349)". Its README quotes LiquidChrist: on RX 9070 XT, 14 of 100 world loads lost with stock shaders, none of 100 with two of them guarded.
**Relation**: likely a rebuild/rebrand of the same guard as B-001 (its release also ports the translator guard from vodka-rdna #323 per VODKA 0.8.0 notes). Evaluate whether it adds any shader beyond our 20 guarded / VODKA's 13 when we do the B-001 diff.

**2026-12-20 update**: vodka-rdna **v1.5.0-pre.1** (12-19 17:55Z, PR #363) merges upstream VODKA 0.8.x launcher/overlays + weather/shader/memory/stability fixes; translator changed → shader/pipeline cache rebuilt once. Also in digest: `4501acc702` "Merge the VRAM leak fixes", `55445547bd` traces off accel structures not submitted, `802c39c009` map streamed geometry 2MiB chunks/8MiB heaps on tight cards, `09c65b1a0a` 2MiB RT slabs on tight cards, `e8b3277ff1` retire freed view slots in two phases. → candidate set for triage (not yet evaluated in our tree).

**2026-12-20 03:30 T-015 triage**: #349 的 12 个 shader 对我方零新增（均在 21 个 guarded 内）。v1.5.0-pre.1 真正应追 4 件：`02b78aee97` placed texture 未随 pager unmap 驱逐（`resource.rs:3616`/`:3910` append-only；**port-candidate P2/VRAM**，T-110）；`e8b3277ff1` freed view slots 两阶段退役（`slotfree.rs` 仍 FRAMES=3/LIMIT 65_536；evaluate P2，T-113）；`55445547bd` trace 不绑未提交列表（rt.rs 无 host-list/submitted 跟踪；evaluate P2，T-114）；`5db08082f0` paging wait heartbeat（`residency.rs` 无 heartbeat；evaluate P2，T-115）。

## B-003 · BedLarp (sanzaru-js, "larp-amd 4.6 tuned for AMD RX 9000") — shader switches + FG async queue

**Source**: https://github.com/sanzaru-js/BedLarp (README). Claims on RX 9070 XT (4K, FSR balanced): "shader switches give DXIL −9.7 % and about **+6 % fps**"; also "Crash while the shaders are built (RX 9000, `amdxc64.dll`) fixed in 4.6".
Items to evaluate (most are env-switch style on its larp-amd base):
- translator switches `LARP_ADDR_FOLD`, `LARP_SHADER_OPT` bits, `LARP_RDNA_FLOAT=15`, `LARP_F16_HOST` (off by default)
- `LARP_FG_ASYNC=1` — FSR FG on its own compute queue
- held presents locked to 30 fps grid; CPU dedup / mimalloc / BCPack AVX2
**Our action**: read its README/diff; pick only low-risk switches that map to our tree (our shader translator is newer/different; test each). **Priority**: medium (fps/quality). **Status**: candidate.

**2026-12-20 T-015 triage note**: 本窗 BedLarp 0 条提交。旁证（Aetos 1.9.5 `ec08e337d7`/`5c805b2414`/`81a3a1b333`）：实验性 shader 路径（native bitops / quad swizzle / WIDE / DOM_LOADS）在 AMD 实机导致 shader GPU hang 后被改回 opt-in → 我方此类开关只做 env 试验、**不设默认**。

**2026-12-20 04:10 T-091 评估（D-020，`albus/triage-T091-bedlarp-20261220.md`）**：BedLarp（GPL-3.0，HEAD 2b2bba8e，larp-amd 4.6 分叉）7/11 项已在基线（amdxc64 cap8+guard `make.rs:4003-4015/4905-4914`、ADDR_FOLD exact、GUARDED=512、NATIVE_F16=1024、FF dedupe、mimalloc、BCPack AVX2）；`LARP_RDNA_FLOAT` 余位 MAX_MIN/LEGACY/FRACT 缺 → T-124（env-only 一车，不设默认）；FG_ASYNC 需真 compute 队列不移植；**同名不同义**：本树 `LARP_ASYNC_COMPUTE`/`LARP_SHADER_OPT` 位序与 BedLarp 不同，勿照抄。

## B-004 · VODKA / vodka-rdna small wins

- **draw-record pool 20,000 → 40,000** (vodka-rdna v1.4.2 #349: "A full draw-record pool no longer crashes the game: 40,000 records instead of 20,000 (`LARP_RECORD_POOL=0` keeps the game's)"). Our tree uses `LARP_RECORD_POOL_MB` (default 1024 in `larp-gpu/src/passrec.rs`) — check whether our equivalent limit can hit the same crash; evaluate raising it. **Status**: candidate.
- **XeSS FG 3x/4x on AMD** (vodka-rdna, needs Intel `libxess_fg.dll` 1.3.1.78 + xeunlock memory patch + xepacing; switches `LARP_XESS_MFG_UNLOCK=0`, `LARP_XESS_FG_PACING=0`). We have FSR FG 2x + MVFG up to 6x already; XeFG is an optional third path. **Status**: candidate, low priority, requires third-party DLL not shipped.
- **DLSS 5 neural rendering on AMD** (vodka-rdna pre.4, separate nr package; experimental). **Status**: watch only (experimental, separate native blob; not for mainline yet).
- **FSR version option** (vodka-rdna): ours already has `LARP_FSR_VERSION` + `LARP_FSR_FG_VERSION`. **done** (upstream).
- **2026-12-20 evidence**: **Jaxe v2026.12.19.1** (`8314f0430e`, PR #345) "fix(gpu): prevent null writes when the draw record pool fills" — two workers compete for the last free record, null write at `+0x4f3fc13`; pool 20,000→40,000 on Series X/S builds (credits VODKA #3802). Directly maps to our `LARP_RECORD_POOL_MB` (default 1024 in `crates/larp-gpu/src/passrec.rs`) — evaluate whether our equivalent can hit the same crash, then port or raise. **Status**: candidate (elevated within B-004). **2026-12-20 03:2x 更新**：上游 main `5617766a`（#371）已把 48-byte record pool 扩到 40k 并 guard overflow——本轮 D-012 rebase 到 `08d3ea9956` 已随基线纳入，此子项无需另行 backport（保留为已到位证据）；Jaxe #345 其余差异继续观察。

**2026-12-20 03:30 T-015 triage note**: Jaxe #345（`8314f0430e` / merge `6678f9bb28`）与上游 #371（`5617766a`，已在 `08d3ea9956`）同源 → 该子项**已到位/关闭**（`apps/larp/src/record_room.rs` 在树内；`LARP_RECORD_POOL_MB` 保留独立预算项）。PANDIK `67f740c639`（全默认关的 VRAM pack / RT_COMPACT）与 B-002 候选重叠，并入显存候选观察（T-120）。

## B-005 · tequila (recompdev) — CPU scheduling / pacing

**Source**: https://github.com/recompdev/tequila (v0.4.3, 12-19 03:27Z; VODKA-based, NVIDIA-leaning). Items possibly interesting for i7-12700K (hybrid P/E):
- "HybridAuto P/E-core scheduling, spin-then-yield locks, tuned thin workers"; 8 recording workers on 16+ threads; "fixed Reflex / FSR FG / XeFG frame-cap & VSync pacing"; WDDM paging-stall watchdog.
- "gated NVIDIA-only paths cleanly for AMD Radeon and Intel Arc GPUs" — no RDNA4-specific fix.
**Our action**: check which are already in our newer main (`LARP_SUBRENDER_WORKERS`, priority code in `hle`), and whether any FSR-FG pacing fix is missing upstream. **Status**: candidate, low-medium.

**2026-12-20 03:30 T-015 triage（tequila 256 条全部分诊）**：tequila 是 VODKA 系（NVIDIA 定向）分叉 + LMB v0.6.3/v0.7.0 移植；**没有一条**直接修补我们主故障类（`0x887A0006`/`0x141`/ring UAF/amdxc64）的未覆盖缺陷。分类：崩溃/稳定 39、CPU 调度 20、性能 71、画面 14、工具/发布/merge 107、其它 5。
- **B-005a（test-first P2，env-only 一车，T-111）**：`59c45af262` subrender 线程 5→8/auto —— 本树已有 `LARP_SUBRENDER_WORKERS=auto`（`apps/larp/src/subrender.rs:1-2,722-870`；默认 BUILT=5；>5 自动关 async switch），零代码即可试（需发车）。
- **B-005b（port-candidate P2，T-112）**：`b96613af87` cardmem OOM 应急回收 + 单次重试（Adapted from LMB v0.7.0；本树无 `cardmem/commit.rs`，需把 `card_pool::trim/trim_spill_caches` 映射到 `texheap::keep_empty(0)`/`mips::trim_kept`；与 B-001 VRAM 压力场景互补；独立变量一车一改）。
- **B-005c（evaluate-first P2/P3，并入 T-120）**：`dd79d7b11f`/`67fc363281` WDDM 分页 stall lease 喂标题 watchdog（本树无 lease；`LARP_TITLE_WATCHDOG=0` 是直接禁 watchdog）；先取证 0x141 是否伴 >2s 提交/分页卡顿。
- **B-005d 低优先观察**：`f4227ff136`（仅 <15 GiB 卡）、`fe6452c4b2`/`70cabbb080`（8 GB/分叉）、`5746358b2c`/`cf56c75d06`/`6995186094`/`9de812b380`（分叉自有 thread_policy/大页 arena/guest 锁，本树无模块）、`64b11a31d4`（in-play cap）。
- **已收口/不移植**：`8e02c817b5`（本树 cardmem.rs:1642,2520,374 已有）、`9838dda27f`（本树 pager 默认 yield、park 是 opt-in，勿移植 park 默认；8–10 GB budget 对 16 GB 不适用）、`6477d511cf`（kill switch 已有 shader_replace.rs:429-464）、`10574d6e09`（等价 `LARP_RECORD_SET_GUARD` 已有 hooks.rs:1001,1347 默认关）、`d1ddaed761`（本树无 VODKA 式 pending 屏障队列）。交叉：tequila 无 committed-guard/ray-query 提交（B-001 不变）；无 draw-record 池提交（`10574`/`00fed` 是游戏对象池，勿混 B-004）。

## B-006 · larp-more-better (LMB) — visual fixes + build/perf ideas

**Source**: `github.com/larp-more-better/larp-more-better` (★864; v0.7.0-hotfix2 pre 12-18 10:43Z; stable v0.6.3 12-16 23:01Z; upstream `git.gtahub.st/cuddlyblanket/larp-frontier`). Referenced by vodka-rdna 1.4.2 ("visual-quality fixes from larp-more-better v0.6.3: shadow comparison samplers compare again, less texture shimmer, held settings that caused glowing hair, white fog outdoors, vanishing trees and blocky lamp tiles (`LARP_ULTRA_HOLDS=0`), hair tile shadows, water ghosting and fog fixes") and VODKA 0.8.0.
**Other ideas**: Fat-LTO + PGO dual-arch build (`larp.exe` x86-64-v3 + `larp-znver5.exe`), "RT pool −42%", hotfix via drop-in zip without recompiling shaders, `lmb.toml` + F10/F9 settings, Native Graphics tab.
**Our action**: check whether main already has the visual fixes (grep / release notes); if not, evaluate port (GPL-3.0). Build tricks: PGO/LTO we can adopt in our build pipeline. **Status**: candidate (quality/perf).

**2026-12-20 03:30 T-015 triage note**: LMB 本窗仅 2 条：`5c6340cd22` = v0.6.3 发布快照（18 文件 +984/-269：`emit/buffer_tests|exchanges|lower.rs`、`perf_flags.rs`、`sort_ray_tiles` 测试等），`309fb14f1f` = v0.6.2 首次整仓快照（300 文件，not-relevant）。我方基线已有 `shadow_ray_tile_sync`/`tiled_shadows`/`fog_tile_bounds`/`buffer_tests`/`perf_flags`，其余视觉项（阴影比较采样器、纹理闪烁、发光头发、白雾、树消失、水面鬼影等）需与 larp-frontier v0.6.3 逐项 diff 后再定；Allan `b31fca6d32` v60 带入同源 v0.6.3 编译器内容，与 B-006 合并同一次 diff（T-120，P3）。

**2026-12-20 04:00 T-120 复核（D-019，`albus/triage-T120-20261220.md`）**：LMB v0.6.3 `5c6340cd22` 的循环退出守卫折叠与本树等价（`lower.rs` folded_latch/latch_next）；perf_flags 三开关本树无此模块；**缺失仅 `group_derived/bounds`（群组索引 LDS 标题上限钳制，`lower.rs:12952-12953`）→ T-122 P3/M**（改 lower.rs 会变 `sources()` 哈希→shader cache 重建）；scan_blocks/LDS reduction 留 evaluate-first。Allan 超集项 grep 0 留档。

## B-007 · VODKA 0.8.0 other items

- PS5 Pro preset, 120 fps cap, F9 showing real FPS alongside displayed when FG active. Check our `settings.rs` frame-rate choices (our tree currently exposes 15/20/25/30/40/60 in F10; `LARP_FRAME_RATE` env accepts 1..1000 — verify whether 120 via env works on main 6213361c). **Status**: candidate (UX, low risk).
- `LARP_COPY_ENHANCED_BARRIER` (skip COPY-queue GLOBAL enhanced barrier on AMD) — **already in our base (6213361c, from #2593)**. **done**.
- #6475 shadow query helpers / #3624 FSR 2x pacing via FidelityFX swapchain — **already in base**. **done**.

---

## B-008 · ReVive (VictoryX-dev) — copy-queue reorder (+8–12 % fps) & PSO cache ideas

**Source**: `github.com/VictoryX-dev/Revive` (original VictoryX line; AMD-first; Tauri launcher; pre-releases on merge). From its README (found 12-19): it found that putting the copy queue behind the host queue caused streaming hitches; default changed to unordered copies (`VICTORYX_PIECES_COPY_UNORDERED`) — A/B average frame **+8–12 %**; LZ4 pack of PSO cache (`VICBLOB2`); `IoRing` DirectStorage.
**Our action**: compare with our `larp-gpu` copy/submission path (we already have `LARP_OPT_COPY_BATCH=0` on AMD for 0x887A0006 + #2593 barrier skip). The idea = submission ordering/queueing of copy work; read its README/diff to see whether the gain is from ordering or async compute; test as one variable (perf car) after stability. **Priority**: medium-high (fps, independent of ray-query guard). **Status**: candidate.

**2026-12-20 04:00 T-096 评估（D-019，`albus/triage-T096-revive-20261220.md`）**：**already-in-baseline**——ReVive 的 +8–12% 是 ordered vs unordered A/B（jaxe 排序、后被 ReVive `d64150f` 默认反转关闭）；本树 `host.rs:15722-15819` 无 copy→host wait、`copy_queue.Wait` 仅 `host.rs:18076` 几何 tile unmap → 本就 unordered，无收益可移植；**D-014 首候选作废**。附带 `VICBLOB2` LZ4 PSO pack（`blobs.rs:569` 仍 VICBLOB1）/IoRing 缺失 → T-121 P4 evaluate-first。

## B-009 · Jaxe (JaxeMaster) — AMD RX 6000+ layer with versioned launcher

**Source**: `github.com/JaxeMaster/Jaxe` (★72; v2026.12.18.7 12-18 07:05Z; manager MrEikka; mirrors `git.gtahub.st/MrEikka/jaxe`). Layer for AMD RX 6000+; version switch + rollback launcher, per-install `jaxe.ini`, shared saves, FasterMP (ex-SixM) multiplayer component; VODKA 0.7.7 credits MrEikka/jaxe (fixes flowed in via ByBogdy).
**Our action**: scan its changelog for AMD-specific fixes not yet in larpcity main (shader switches / memory). Low priority compared to B-001; keep watched in `upstream-status.md` (**added**). **Status**: candidate.

**2026-12-20 03:30 T-015 triage note**: 本窗 Jaxe 23 条中 22 条是版本发布快照（无 body；代码为 `crates/jaxe-*` 重命名副本 + 独有模块 rebar/phone/jaxe-ultrawide/xefg/RX6000 自动配置）；除 #345（已由上游 #371 覆盖、见 B-004）外无单条可审通用价值 → 维持 watch-only、不排期移植。Aetos 的 async compute / 窄 buffer 屏障属 GPU 层独立候选（T-116/T-117），不挂 B-009。

## B-010 · XSEmu / other runners (watch only)

`zortos293/XSEmu` (★1,694) translates Xbox Series shader machine code → HLSL → DXIL; generic Xbox GDK runner, GTA6 only reaches "world without lighting". Not a source of GTA6-specific fixes for us; **watch only** (added to watcher).

---

**2026-12-20 03:30 T-015 extended 观测结论**：sixseven 6 条核心修复已在上游基线（`19993c9438`→`lower.rs:20173`/`shader_replace.rs:1119`；`04b2cc801c`→`readbacks.rs`/`heaps.rs:1136`；`71bc0067e6`→`dstorage.rs:1865`；`fb10fca1cb`→`draw.rs:6388` 等；`edd7fdb1f0`→`manifest.rs:1651`；`4c003a2998`→`texevents.rs`/`cardmem.rs`），余 `5b1a1ac471` 为 P3 候选（T-118）；`77f384b55d` 大规模实验（自有 `queue_probe.rs`）evaluate P3 不立项。Aetos 1.9.6 `1e85539c83` 大多已覆盖、2 小项 P3（T-120）；`2aaaafe952` 真 compute 队列（T-116，P2 evaluate）、`8a5304dd98` 窄 barrier/fat LTO（T-117，P2 evaluate）。LMB/Allan/PANDIK/wizardslop 见 B-006/B-002/T-120。XSEmu 本窗无提交。

## What we already have (no backport needed)

| Upstream | Commit | What |
|---|---|---|
| larpcity main | `LARP_COPY_ENHANCED_BARRIER` (#2593) | AMD native Windows defaults skip the COPY-queue GLOBAL enhanced barrier (triggers `0x887A0006` on SDMA) |
| larpcity main | `LARP_HEAP_FIRST_LANE`, `LARP_NO_LIVE_QUADS`, `LARP_LOOP_EXIT`, `LARP_JOIN_EDGES`, `LARP_COMPILER_GUARD` | AMD Windows shader/compiler stability defaults (as AMD package `82da929b`) |
| larpcity main | `LARP_COMMITTED_GUARD` (Intel form, env-forceable) | committed-triangle ray-query guard (translator + 20 compute shaders) — B-001 |
| larpcity main | `LARP_FSR_VERSION`, `LARP_FSR_FG_VERSION`, `LARP_FRAME_GENERATOR=fsr/mvfg`, MVFG 2x–6x, `LARP_FRAME_RATE` 1..1000 | upscaler / frame-gen knobs |

---

## 2026-12-20 初次提交级扫描（`thirdparty_watch.py`；全部 untriaged，供逐条核等价/立项）

> **注（2026-12-20 03:30，T-015 完成）**：本节为初扫（02:19）重点摘要；622 条**逐条分类 + 重点候选核实**的最终结果见文末「2026-12-20 622 条提交级 triage（T-015）」。分诊明细：`albus/triage-vodka-vodka-rdna-20261220.md`（313 条）、`albus/triage-tequila-20261220.md`（256 条）、`albus/triage-others-20261220.md`（53 条）；合计 313+256+53=622。

- 范围：13 个 commit-tracked repo（core 7 + extended 6，均 GPL-3.0；`XSEmu` 只跟 release）。**2026-12-20 02:55 审计更正**：初扫（02:19）每仓只取 `per_page=50` 一页，vodka / vodka-rdna / tequila 被静默截断，152 条低估约 4 倍；加分布式分页（per_page=100 翻页）并改为失败不前进 head 后重扫（window = 12-16T18:19:17Z 起，不是 12-18），共 **622** 个代码 commit：vodka 128、vodka-rdna 185、tequila 256、LMB 2、Jaxe 23、wizardslop 1、Allan 5、sixseven 10、PANDIK 1、Aetos 11；Revive/BedLarp/LumeGX 窗口内 0。全量清单：`mainline/thirdparty-commits.md`；旧 152 条 digest 存档 `albus/thirdparty-digest-prefix-audit-20261220.md`。**规则**：先看我们树里是否已有等价实现，再进 `BACKPORTS.md`（源 repo+SHA、目标文件、风险、一车验证）。
- **VODKA（v0.8.0/0.8.1 之后；128 条，初扫 37 条中的重点）**：`be442fa838` skip registry lock on untracked descriptor teardowns (#4088)；`d3491718be` pipeline workers for a warm startup queue；`b86717595c` reuse refresh scratch lists & hash shadow ranges w/o SipHash (#4270)；`03bb7da03c` keep concurrent GPU failures from cutting off DRED logging；`166e067792` collect DRED once on generic device removal & FG fence loss；`0ed001f0bd` flush pending barriers before recording indirect clamps；`9eaebdc8d4` split oversized trail/scattering dispatches (#4224)；`65c272daeb` repair incomplete streamed textures on a complete 2D read (#4020)；`e4cf540288` comparison sampler mip bias (#4160)；`8f400a64e1` preserve unused descriptor ranges across bundle refills (#4007)；`c21b51c3bb` shared pager slots out of reuse during storage writes；`7fc1ea06e3` subrender mirror filter weights (#3543)。
- **vodka-rdna v1.5.0-pre.1（185 条）**：`4501acc702` VRAM leak fixes；`55445547bd` traces off accel structures not submitted；`802c39c009` 2MiB streamed geometry / 8MiB heaps on tight cards；`09c65b1a0a` 2MiB RT slabs；`e8b3277ff1` retire freed view slots in two phases；`56eaa08019` R11G11B10 alias-pool；`08c8d0488e` port shader fixes from VODKA 0.8.x。
- **tequila 0.4.3（256 条）**：`0adef6b614` inherent job-system hooks off while ASI mods loaded；`e3a51c1a04` NPC fade flicker / cap pipeline workers open world；`d1ddaed761` flush pending enhanced barriers before indirect clamp；`b96613af87` bounded OOM commit give-back with retry；`33d96071be` LMB 64KiB radix page table port；`e39ba54c36` faint quad fades。
- **Jaxe（23 条）**：`8314f0430e` draw-record pool null write / 20k→40k（见 B-004）；`9b38aa30a8` v2026.12.18.17；`e47f7f98da` v2026.12.18.15。
- **extended 6**：Allan `b31fca6d32`（v60 LMB v0.6.3 compiler + WDDM spill guard）、`a1ad7038ca`（sky/volumetric flicker & NaN）；sixseven `5b1a1ac471`（reject removed fences before skipping deps）、`77f384b55d`（retire depth descriptors safely and verify GPU progress）、`edd7fdb1f0`（keep diagnostic paths out of pipeline keys）；Aetos `6554881416`（experimental frame pacing & heavy pipeline admission）、`1e85539c83`（Vodka shader safety & GPU stability ports）；wizardslop `5ec975fd09`（LARPSLOP 0.7.3）；PANDIK `67f740c639`（v2.2 VRAM/RAM/RT savings）；LumeGX-RDNA1 近 2 条为 CI/清理（code 0）。
- 跟踪方式：`thirdparty_watch.py`（每次现有每日 watch 自动刷 digest；新项目随时 `--add owner/repo`）；**不另建定时发现任务**。


---

## 2026-12-20 622 条提交级 triage（T-015 完成；三分诊报告见 albus/triage-*.md）

- **口径**：digest `mainline/thirdparty-commits.md` 622 条（12-16T18:19Z 起）= vodka 128 + vodka-rdna 185 + tequila 256 + 其余 7 仓 53。自动分类（关键词+area）+ 重点候选逐条经 GitHub API 取正文/文件并对照本树 `08d3ea9956` 源码定位（grep/行号取证）。
- **汇总分类（622）**：崩溃/稳定性 **122**（v/rdna 59、tequila 39、extended 24）；CPU 调度/节奏 20（tequila）；性能 **133**（53/71/9）；画面/质量 **58**（39/14/5）；工具/测试/发布/merge **265**（146/107/12）；其它 24。多数为「基线已有等价（且常更新）」或「分叉自有、不适用」。
- **总判断**：三类仓均**未发现**可直接补齐我方未覆盖主故障类（`0x887A0006`/`0x141`/ring UAF/amdxc64）的确定性修复；可执行候选集中在 **VRAM/槽位（vodka-rdna v1.5.0-pre.1 4 件）**、**CPU 成本（subrender workers / cardmem OOM）**、**GPU 层评估项（Aetos）**。
- **新候选 → 台账 T 编号（全部进队列）**：

| T | 候选 | 来源 | 判定/优先级 | 本树证据 |
|---|---|---|---|---|
| T-110 | placed texture 随 pager unmap 驱逐（`LARP_PLACED_UNMAP_EVICT=0` 兜底） | vodka-rdna `02b78aee97` | **port-candidate P2（VRAM 泄漏）** | `resource.rs:3616` "Kept for the run ([PLACED_TEXTURES])"、`:3910` append-only |
| T-111 | subrender workers 5→8/auto（env-only test-first） | tequila `59c45af262` | **test-first P2（需发车）** | `subrender.rs:1-2,722-870` 已有 `LARP_SUBRENDER_WORKERS=auto`、默认 BUILT=5、>5 关 async |
| T-112 | cardmem OOM 应急回收 + 单次重试 | tequila `b96613af87` | **port-candidate P2** | 无 `cardmem/commit.rs`；映射 `texheap::keep_empty(0)`/`mips::trim_kept` |
| T-113 | freed view slots 两阶段退役 | vodka-rdna `e8b3277ff1` | evaluate-first P2（UAF/崩溃类） | `slotfree.rs` 仍 FRAMES=3/LIMIT 65_536/"oldest pushed early" |
| T-114 | trace 不绑未提交列表构建 AS | vodka-rdna `55445547bd` | evaluate-first P2（device removal 类） | `rt.rs` 无 version→host-list+submitted 跟踪 |
| T-115 | paging wait heartbeat | vodka-rdna `5db08082f0`（#213） | evaluate-first P2（VRAM 压力卡死） | `residency.rs` 无 heartbeat |
| T-116 | 真硬件 Async Compute 队列 | Aetos `2aaaafe952` | evaluate-first P2（需一车 A/B） | `queues.rs:79` COMPUTE_TYPE=DIRECT；`allocators.rs:89` 仅 DIRECT/COPY |
| T-117 | 窄化 legacy buffer 屏障 / Fat LTO | Aetos `8a5304dd98` | evaluate-first P2 | `list.rs:2065-2070` 退化 UAV_BARRIER；`Cargo.toml:74` lto=thin |
| T-118 | fence u64::MAX 队列进度校验 | sixseven `5b1a1ac471` | port-candidate P3（+16/-6） | `host.rs:12143` completed_fence 仅 relay 用；`order():17706` 等裸比较 |
| T-119 | DRED 并发/removal reason、clamp 前 flush、流式纹理修复 | vodka `166e067792`/`03bb7da03c`/`28398694f6`、`0ed001f0bd`、`65c272daeb` | P3 小改/诊断 | `host.rs` 已有 d7baab88/1072b960；`indirect.rs` 有 wait 无 flush；`mips.rs` 无该逻辑 |
| T-120 | 评估池：Aetos 1.9.6 小项、PANDIK VRAM pack、LMB v0.6.3 diff、Allan v58–60、tequila stall lease | 上述各报告 | P3 evaluate-first | 逐项证据见 `triage-*.md` |
| T-099 | 优先级重排（D-014） | 本 triage | DONE | 见 `DECISIONS.md` D-014 |

- **已在基线/明确不移植（不再排期）**：`c21b51c3bb`/`10d6e2ae6e`（上游 #368）、`9eaebdc8d4`/`02c46ad57c`（上游 #454/#441178b1）、`b86717595c`（shadow FastSet）、`9d732b4753`/`5eb2c10b85`（c16059b3）、`38e57bdabf`（3384f9f0）、`64ecb2a40e`（#371/B-004）、`14e5066900`/`d6710c42a0`/`6a180282b7`（13/12 shader 均在 21 guarded）；`eb0b597f03`（job WaitOnAddress 勿移植）、`f0f9529b63`（Wine）、`9719ac4978`/`bee70e658d`/`e4cf540288`（无 mip-bias 采样器功能）、`8f400a64e1`/`61a735b97e`（设计不同）、XeSS/neural/LOOP_TAILS（watch）；tequila 多数 NVIDIA 向 shader/perf、分叉自有模块不适用。

- **2026-12-20 03:41 离线可移植性实测（D-016/D-017）**：T-110/T-112/T-113 不能直接 apply（75,890B/8 文件/50 hunks 5 文件失败；15,130B 依赖不存在的 `card_pool::trim`；26,792B 依赖不存在的 `submitahead.rs`）→ 降 P3/BLOCKED 待重设计；T-114/T-115/T-117 初评保留 TODO；**T-118 已适配落码 `5cd730ca`**（host.rs `queue_progress` 替换 7 处裸 `GetCompletedValue`，`cargo check` pass；未入 087E967E，待独立一车复验）。

- **2026-12-20 03:50 离线复评（D-018）**：**T-114 已适配落码 `119856cb`**（rt.rs `Recorded/Earlier/visible_version/earlier_of`；直接 trace 只见本列表或已提交 TLAS 版本，否则回落 empty；单测 3/3 pass，未入 087E967E）；**T-115**（paging wait heartbeat，24,143B/6 文件；本树无 `residency::wait_for`/heartbeat/trim_idle_card_spare，descriptor wait_for 为非阻塞排队）→ 降 P3/BLOCKED；**T-117**（Aetos 44,533B：窄屏障 +350 行需重写；Fat LTO 仅构建参数，需隔离 target-dir + 一车 fps A/B）→ 降 P3/BLOCKED。

## R-39 新候选（2026-12-21，watch 刷新；仅入队未移植）
> 详细证据：`albus/upstream-delta-triage-20261221.md`（上游 08d3ea99→21dda7b2cc，41 提交）与 `albus/watch-r39-triage-20261221.md`（三方 68 代码提交）。全部不触 shader 翻译源（无 Cache FULL；仅 #474 PARTIAL）。

| T | 事项 | 来源（sha / PR） | 判定 | 本树状态 |
|---|---|---|---|---|
| T-149 | host-copy/placed texture 初始化发布出锁 + 按址 pin（title 纹理 UAF） | 上游 `4df5b314`（#484） | P1（Batch-1） | resource.rs:1608/1724/2748/3593 has-bug；干净 apply |
| T-150 | call_after 保留 rdx/xmm1-3/SEH | 上游 `3208b5d6`（#506） | P1（Batch-1） | after.rs has-bug；干净 apply |
| T-151 | pager 页等待防饿死 + 拒绝 recommit 记录进崩溃报告 | 上游 `618075f6`（#407） | P1（Batch-2） | pager 仅 spin_loop；干净 apply |
| T-152 | mip CPU 缓存按 handle + 流式缓冲限界 + detile 打包 | 上游 `ef87ad57`（#469）+ 前置 `c3208d14`（#438） | P1（改动大，复核后单独/并入 Batch-2） | mips.rs has-bug |
| T-153 | 进程外写崩溃 dump（修 0 字节/冻结） | 上游 `61d2396e`（#128/#6904） | P2（诊断批，须确认） | crash_dump.rs:429 进程内 |
| T-154 | 限界投机 detile、合并写、pager 锁外 reap | 上游 `a53afb44`（#489） | P2（依赖 T-151/T-160/T-149） | pager/texevents has-bug |
| T-155 | 昂贵 GPU 诊断改 LARP_DIAG_CHECKS opt-in | 上游 `9125a859`（#414） | P2（前置） | 无该开关 |
| T-156 | alias Through 缓冲锁外创建/退役 + 代际守卫 | 上游 `95447175`（#475） | P2 | texture.rs:76/87/97/496 has-bug |
| T-157 | 缓存 miss 代际复用 + plane PSO 锁外初始化 | 上游 `82cdc7ce`（#476） | P2（#526 前置） | host.rs/cache.rs has-bug；不改 T-129 |
| T-158 | 可写 UAV 绑定前驱逐上传镜像 | 上游 `b1b80864`（#370） | P2（依赖 #414/#343/#445） | has-bug |
| T-159 | 跨 list 深度读布局按提交顺序和解 | 上游 `ffce0345`（#526） | P2（依赖 #414/#476/#409） | has-bug |
| T-160 | pager 小类预算 exact-fit 修复 | 上游 `173d01ef`（#461） | P3（随 T-151 同批） | pager.rs:1847 |
| T-161 | LARP_CUBE_ARRAYS opt-in 视修（路灯 cube array 采样） | PANDIK `d35e263899` | P3 evaluate-first，Cache FULL | lower.rs:20578 仍按 cube |
| T-162 | first-chance 异常日志按址限流（每址 3 次全文后计数；`LARP_EXCEPTION_LOG_ALL=1` 恢复） | PANDIK `414a238e06` | P4 DOING（R-48 `c5ee839d`） | 已落码：crash.rs +104/-4 + manifest.rs RUNTIME_ONLY +1（本 fork 无 loader/manifest.rs）；Cache NONE；待重编（D-024）；已编入 B7 20CAB384（R-50 车验中） |

- **R-41（2026-12-21，D-048）**：上游 `08d3ea99..21dda7b2cc` 41 提交已**全量 merge** 入 mainline（merge commit `4a0d0e6f`，0 冲突，check+定向测试绿，Cache 仅 #474 PARTIAL）。上表 T-149..T-160（及原 WATCH/SKIP 的 29 项）均随 sync 入树，待重编+单变量车（D-024）；T-161/T-162 为三方 PANDIK 候选仍待评估，不在上游 merge 内。

## R-43 新候选（2026-12-21，二轮 watch：上游 31 已 merge + 三方 306 分诊）
> 上游 31 条已全量 merge `bbb81966`（+T-177 修复 `dc42583c`）；证据：`albus/upstream-delta-triage-r43-20261221.md`、`albus/t177-shader-test-tdr-20261221.md`、`albus/watch-r43-tp-tequila-aetos.md`、`albus/watch-r43-tp-jaxe-lumegx.md`。

| T | 事项 | 来源（sha） | 判定 | 本树状态 |
|---|---|---|---|---|
| T-164 | 上游 shader 三件套 #550/#575/#566（#550 wave_base 已按 T-177 回退） | 上游 `c3b32ce1`/`ba7841bc`/`2f9219ce` | P1 已入树 DONE(R-49 过门)（Cache FULL） | 合并解冲突；T-177 回退 #550 wave_base |
| T-165 | warm-manifest/env 卫生 + fork 缺口 LARP_WINDOW_AT RUNTIME_ONLY | 上游 `c0117af1`/`fbaf0650`/`1498da69` | P2 已入树 DONE(R-49 过门) | manifest RUNTIME_ONLY；1 行 fork 缺口待补 |
| T-166 | GPU heap/VRAM 批 #527/#528/#529/#558/#404/#419 | 上游 `46c28d2d`/`94f0f1fb`/`cf6a63f2`/`5c886c0e`/`afdc891c`/`67e46a35` | P2 已入树 DONE(R-49 过门) | Cache NONE；含 d3d12ma shim |
| T-167 | CPU/HLE 锁与延迟小项 #536/#548/#541/#552/#555/#524/#567 | 上游 | P2 已入树 DONE(R-49 过门) | Cache NONE |
| T-168 | 默认行为观察 #376 subrender 镜像权重 / #563 pool-aim reset | 上游 `c990559e`/`60c8c4b3` | P3 已入树 TODO | Cache NONE；待车观察 |
| T-169 | watch.rs 无锁读槽（替 SPANS 全局 Mutex） | Aetos `619f7d7bc8` | P2 TODO | 未移植；+231/-6 含 5 测 |
| T-170 | mips Change.done→PieceMasks + 单趟 cpu_mip0 | Aetos `619f7d7bc8` | P2 TODO | 未移植；+240/-20 含 2 测 |
| T-171 | vmcalls Drop 胶水编掉 + query.rs 空闲免锁 | tequila `1ade8a5a12` | P3 TODO | 未移植 |
| T-172 | AMD 取反分支重写 pass（LARP_AMD_BRANCHES=0 关） | LumeGX `12c21de3fa`+`021fb4cdf8` | P3 TODO evaluate-first | 未移植；Cache FULL 默认改全部 AMD 翻译 |
| T-173 | 比较采样器 filter 以 0x80 替换 reduction 位（0x180） | LumeGX `45f73a8264` | P3 DOING（R-48 `0693273c`） | 已落码：`from_words_for`（filter & !0x180 \| 0x80）+ emit/mod.rs + shader_replace.rs + 新测；Cache FULL；待重编（D-024）+ 一车；已编入 B7 20CAB384（R-50 车验中） |
| T-174 | JAXE_AMD_LOD_FIX opt-in 3 像素程序 LOD dither→s_nop | Jaxe `0a067c250c` | P3 TODO evaluate-first | 未移植；Cache FULL（3 程序键） |
| T-175 | 体积雾重建历史权重修正（4 程序 Code 规则） | Jaxe `c21cedbc49` | P3 TODO | 未移植；Cache FULL |
| T-176 | Anti-Lag 2 慢调用守卫（opt-in） | Jaxe `df844438`+`b720fac0`+`23db6dfe` | P4 TODO | 未移植；Cache NONE |
| T-177 | 新 TDR：p4_4_wave64_emulation_readfirstlane_pair_and_ballot_dedup | 上游 #550 回归（`c3b32ce1`） | P1 DONE（A2 `dc42583c`） | 已修：恢复 pre-#550 wave_base；p4_4 pass；lib 511/2 |

---

## R-197 全量分诊（2027-01-01 23:30 GMT+8）：主线 1295 提交 + 三方 206 提交 + 新项目

> 证据报告：`albus/_r197_upstream_1295.md`、`_r197_thirdparty.md`、`_r197_new_projects.md`、`_r197_gaps.md`。总账 793 项，新入 T-779..T-793。规则不变：GPL 兼容 + 署名 + 一改一 commit + 一车一变量；**任何改 `crates/larp-shader/` 或 `shaders/` 的回填 Cache FULL/PARTIAL，须机主明确授权整体重编，且等当前在跑车次退出后执行**。上游 1295 提交里无任何 bit35 修复（env 文档删的 46 行全是本 fork 自研开关，合并不可覆盖）；已在 HEAD 的 10 项等价（a4ddc69f / 590b18e6+8b42cb2d / a6757f7f / f7f4dc10 / fe1e73a5 / 52489175 / 85495285 / 98cf5b3f / 1b3be7de / 97fbba73 等）禁止重复立项。

| T | 事项 | 来源（SHA / 项目） | 优先级 / 状态 | Cache 与备注 |
|---|---|---|---|---|
| T-779 | 整波标志 0x80 按 lane 误判（H1：6 个 RTShadowTrace32TemporalHQ 替换 + 翻译器数值/lane-mask join 标量比较） | 主线 `31c028ed`（#1582） | P1 TODO | FULL；前置 T-781 命中 RT 阴影 + 机主授权；带 `number_mask_tests.rs` |
| T-780 | packed f16 高半掩码误编译（RX 9070 XT 明载，`LARP_BARE_HIGH_HALVES`） | 主线 `b8fc3809` | P1 TODO | FULL；约 6 行核心 + `f16_tests.rs`；与 T-779 同批 |
| T-781 | T-778 零重建单变量 A/B 序列（rt_directional_shadows=off → upscaler=off/native → `LARP_LAMP_CONTACT_SHADOWS=0` → `LARP_LOOP_FOLD=all`） | R-197 四报告共识 | P1 TODO | NONE；不动车、不动重编译；命中后再定回填 |
| T-782 | 帧噪声计数 8→64 帧（`LARP_LONG_NOISE`，叶/发/阴影点状噪声） | tequila `8a68509899` | P1 TODO | NONE（仅 Rust exe）；挂点 `apps/larp/src/hooks.rs:3459`；GPL-3.0-or-later 署名 |
| T-783 | 6 替换 11 处补 `shifted()` host buffer 偏移 | Jaxe `7451313196` | P1 TODO | PARTIAL；我方 11/11 全中；带 `tools/test_heap_shifts.py`；署名 Legend `a5b916a` |
| T-784 | 同型共享波计数 GPU hang（Classic `shaders/replace/07c93bfb77fecebb.compute.hlsl:75-81` 64 线程组适配） | tequila `be52c67138` | P1 TODO | PARTIAL；51 次复现 28 次 DEVICE_HUNG；归 T-748 0x887A0006 线 |
| T-785 | 第二深度程序太阳 tile 高 4bit 屏蔽（`CS_DepthProcessing` `6298cb5bfeb38e94` 2 条 Code） | Jaxe `93e29cedbc`（源 #1676 `faf0398f`） | P1 TODO | PARTIAL（R-201 改判：只重译 6298cb5bfeb38e94）；与 T-656 无耦合不并车；只补 HBO 外的第二个程序 |
| T-786 | Cache NONE 设备移除/RT/屏障批（`e63c5413` 空 TLAS 单三角、`71758d15` 自复制、`786d8c80` split barrier 与 copy sync 分离、`2e05a1d2` 灯影 indirect 分批、`9fe381bd` heap 驱逐等 list、`4329c77b` 写守卫生命周期） | 主线 12-29..12-30 | P1 TODO | NONE；逐项单变量，勿混批；对应 T-748/T-190/T-576/T-582 |
| T-787 | Jaxe Rust 稳定性小改批（`5ff16f0f1d` mips alloc_zeroed、`2577e5378f` 3D depth、`176c596254` crash 栈上头行、`49bc86b537` FG 暂停重试） | Jaxe | P2 TODO | NONE；首因取证项对 T-758/T-764 有用 |
| T-788 | 主线内存生命周期/诊断 NONE 批（`3491f880` 帧重置清陈旧槽、`ce219ef2` torn-down、`8003180e` 常量 18→27 MiB、`4c57e10b` 元素池满等待、`561eb4c8` 搜索终止、`ebe71877` 诊断） | 主线 12-27..12-30 | P2 TODO | NONE；不作 bit35 根治 |
| T-789 | 新项目纳入观察（Clancy、Xiaohu core + 6 支 extended） | R-197 | P2 TODO | 已落盘 sources.json + PROJECTS §8（R-198 先做） |
| T-790 | Clancy 三守卫 / Redline AliasPool −66% / MagicNative-AMD 屏障与 stale RT 撤离 对照 | Clancy v3.1.9 / Redline v0.5.0 / MagicNative-AMD v1.0.0 | P2 TODO | 核实等价后择优，禁整仓合并 |
| T-791 | wave32/GI/mask 后续批（`74d93b13`、`faf0398f`、`98af33b1`、`0a62d021`、`8dcbcfd8`、`83f3af14`） | 主线 12-29..12-30 | P3 TODO | FULL/PARTIAL/NONE；第一回填批之后再评估 |
| T-792 | 显存与流式小改（`dd6a1e1767`、`ac8896975b`、Jaxe 543-2 条、PANDIK v3.4 Classic 子集） | tequila / Jaxe / PANDIK | P3 TODO | NONE；evaluate-first |
| T-793 | 发布与线索台账刷新（四本发布 + 新项目 + T-778/bit35 一手线索归档） | R-197 | P4 TODO | 已落盘 PROJECTS §8 / TRACKING / 本表（R-198） |

**R-197 外部线索（T-778 相关，未成修复）**：Xiaohu v4.2.4 明载 "Dark shadows that flicker while driving: still open" 且镜像灯亮点归 Ray Reconstruction；PANDIK v3.3 车底阴影颗粒归 `light_probes` 四分之一频率（先以 `upscaler=off/native` 判别）；Clancy #2292 与 Clancy #2400 均为 RX 9070 系阴影异常（#2292 驱动号与我们完全一致）。bit35 无可借鉴修复，社区 #2827 的 bit39 先例为 XMP 硬件成因，与机主"硬件没问题"铁律冲突，仅作形态参照。
