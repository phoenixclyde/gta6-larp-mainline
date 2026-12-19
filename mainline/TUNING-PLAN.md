# larpcity（GTA6 移植层）本机全面调优方案 — i7-12700K + RX 9070 XT 16GB（2026-12-19）

## 0. 结论先行

- **现在我们跑的不是最佳配置**：旧基线（`82da929b`，落在 main `5bbbfdb6` 上，比 upstream `origin/main 6213361c` 落后 **218 个提交**）+ 热路径探针（insert/remove/prepare/collect 每个都过 detour）+ 过时的窗口坐标（`4224,0` 在重启后的新布局里落在 DELL 竖屏上）+ 30 fps cap + FG off。**它不是"生产态"，是"取证态"。**
- **优先级**：① 换干净生产基线（最新 main + AMD 默认补丁，无探针）→ ② 对齐显示与分辨率 → ③ 开 DRED 取证、保留 `COPY_BATCH=0`、FG 先关 → ④ 先拿一车"世界内 ≥35 分钟、base ≥30"的稳定局 → ⑤ 再 60 cap → ⑥ 再画质档 → ⑦ 最后才 FG。
- **诚实边界**：`0xC0000005`（title 侧 300 槽 ring UAF）**不是配置能修的**（今天 6 车中 3 车挂在它，40 分钟–3h36 随机）。本方案能消除/压低的是 **GPU 挂起**（`0x887A0006` + WATCHDOG `0x141`）和 **amdxc64 编译崩溃**；ring UAF 的根治仍是第二期的 generation check。

## 1. 现状基线（实测）

### 1.1 硬件 / 显示（19:40 `preflight.py` / EnumDisplaySettings 实测）

| 项 | 值 |
|---|---|
| CPU / RAM | i7-12700K（8P+4E / 20T）/ 64 GB（63.7 GiB） |
| GPU / 驱动 | RX 9070 XT 16 GB（RDNA4）/ **32.0.32031.5009**（2026-12-20 实测；文档旧记 32.0.32029.2010 为过时） |
| DISPLAY1 | BenQ EW3270U：3840x2160@60，at (0,0) |
| DISPLAY2 | DELL SE2423DS（竖）：1440x2560@60，at (3840,-411) |
| DISPLAY3 | **JMGO：3840x2160@120，at (5280,0)** ← 重启后变了 |

> 15:14 时 `wincheck` 记到的是 DISPLAY3 1280x720@(4224,0)。**重启后布局已变**，旧的 `LARP_WINDOW_AT='4224,0,1280,720'` 现在落在 DISPLAY2（DELL 竖屏）上，且 1280x720 窗口配 `resolution=3840x2160` = 4K 渲染缩到 720p 窗。**发车前必须跑 `albus/phase2/preflight.py`。**

### 1.2 部署与配置（当前 `Larp-ringprobe\Larp`）

| 项 | 值 |
|---|---|
| exe | `CA140A7844A20E49`，31,002,624 B，12-19 19:02:47；分支 `probe-b3-82da929b`（82da929b + 探针 v2 + `larp-hle` window-at） |
| 82da929b 是什么 | 在旧 main `5bbbfdb6` 上的"AMD 包构建"补丁：`WINDOWS_AMD_DEFAULTS=true` ⇒ `LARP_LOOP_EXIT`、`LARP_JOIN_EDGES`、`LARP_NO_LIVE_QUADS`、`LARP_HEAP_FIRST_LANE`（AMD/Windows）+ `LARP_COMPILER_GUARD` + pipeline worker 上限 8 |
| settings.ini 非默认 | `resolution=3840x2160`、`upscaler=fsr`、`upscaler_mode=quality`、`frame_generation=off`、`frame_generator=fsr`、`reflex=off`、`global_illumination_quality=high`、`[layer] borderless=on`（**未知键，日志有 warning，无效**） |
| options.ini | `frame_rate=30`、`stream_budget=default`、`fsr_fg_version=3.1` |
| user.ps1 | `LARP_DISPLAY_MODE=borderless`、`LARP_OPT_COPY_BATCH=0`、`LARP_FSR_FG_VERSION=3.1`、`LARP_DS_TRIGGERS=1`、`LARP_PROMPTS=auto`、`LARP_TRAINER=1`、`LARP_RING_UAF_PROBE=1`、`LARP_SAFE_MODE=0`、`LARP_WINDOW_AT='4224,0,1280,720'`（**过时**） |
| 19:03 车实际运行态（日志） | swap chain `3840x2160`、FSR `runs="4.1.2"`（max_render 2560x1440 → max_upscale 3840x2160）、**30.0 fps / 33.3 ms**、GPU wait **0.0 ms**、preparing 0.6–4.8 ms、8k–11k draws/frame；`NO_LIVE_QUADS` on、`heap_first_lane=true`、`bvh_fences=true`、`COMPILER_GUARD` on、workers 8、`COPY_BATCH on=false`、`LIST_REUSE on=true`、`SKIP_UNTOUCHED_LISTS on=true` |

### 1.3 今天（12-19）6 车成绩单

| 启动→结束 | 构建 | 存活 | 结局 |
|---|---|---|---|
| 03:42→04:21 | 84fcbca + 探针 v1 | 38m54s（世界内 36m） | `0xC0000005` **宿主** `larp_gpu::draw::State::bind`：`had[0].len=0x800000008` 写坏 68 MB 堆（唯一一次；之后 3 车护栏 0 命中） |
| 10:50→14:00 | 84fcbca + 护栏 + 探针 | 3h09 | `0x80000003` int3 at `larp-image+0x3bf4`（chain A 邻域） |
| 14:08→14:48 | 84fcbca + 护栏 + 探针 + `LIST_REUSE=0` | 40m28s | `0xC0000005` at `larp-image+0x32631db`（**chain B**） |
| 14:53→15:09 | B3 `82da929b`+探针 `DEF310EE` | 15m32s | `0xC0000005` at **`amdxc64.dll+0xe71854`**（冷 shader 编译；未进世界） |
| 15:14→18:51 | B3 `567FBE82`（+window-at） | 3h37 | `0xC0000005` at `larp-image+0x26284d5`（**chain A**：`+0x257035e ← +0x221c29c ← +0x2215eca`） |
| 19:03→19:18 | 82da929b + 探针 v2 `CA140A78` | 15m07s | **GPU 挂起**：`0x887A0006` device removed + `WATCHDOG-20261219-1918.dmp`（BugCheck **0x141** VIDEO_ENGINE_TIMEOUT）→ 整机冻结，19:19:16 重启 |

对照：同型 `0x141` 看门狗转储此前 4 个（12-07 21:33/23:29、11-11、11-12）；12-07 同卡同驱动已复现 `0x887A0006`（larpcity #2475 → 并入 #3009）；针对该路径的修复（PR #2593：`LARP_COPY_ENHANCED_BARRIER` AMD 默认 off，即跳过 COPY-queue GLOBAL enhanced barrier）**12-16 才进 rc.2，我们旧基线 82da929b 没有**——新生产基线（6213361c）已含。VODKA #4311/#3993/#4331 也是 9070 系 `0x887A0006`。

### 1.4 本分支文档里和本机强相关的事实（`larp-src/docs/`）

- **推荐设置表（16 GB+ 档，点名 RX 9070 XT）**：输出 **1440p**（4K 屏可保留 4K）；upscaler **quality**；**Radeon 上 FG 2x（未设则建议 2x）**（medium，6 份报告）；`global_illumination_quality=high`（RX 9000 上 ultra 有车体三角伪影）；帧率上限 30 vs 60 "报告分裂"。
- **"游戏在任何卡上约 20–30 fps，瓶颈在处理器；upscaler 档位和输出分辨率几乎不动帧率（4 份独立报告）"** ⇒ 别指望降分辨率/画质把 base 拉到 60；能做的是降低 CPU 提交成本（新 main 的 perf 提交）+ 减轻热路径探针 + 把 cap 放对。
- `LARP_HEAP_FIRST_LANE` 就是修 **`0x887A0006` view-heap page fault（AMD Windows RDNA2/3/4，#151/#636）**；`LARP_NO_LIVE_QUADS=all` 修 AMD Windows "进世界数秒后 device removed 0x887A0006"（#353）；`LARP_AMD_GLASS_PREPASS` 默认在原生 Windows AMD 跳过（amdxc64 崩）—— 这三项在 82da929b 里**已默认生效**（日志确认）。
- `LARP_COMPILER_GUARD`：捕获 amdxc64 编译 worker 崩溃，坏 pipeline 记入 `warm-bad.txt` 下次跳过；AMD 下 worker 上限 8。**只能兜 worker，主线程编译器崩兜不住**（14:53 车即如此）。
- `larp.exe tdr --delay N`（5–60）：同设 `TdrDelay`+`TdrDdiDelay`，`--reset` 还原；**重启生效**；`TdrLevel` 不动 ⇒ 真挂 GPU 只是**晚 N 秒才 reset**。**12-19 网查结论：无权威依据，社区意见相反，不建议当修复**（真挂起只是把 2 秒拖成 10 秒、把崩溃变成更久冻结；VODKA #4331 里改 lockup_timeout 也改变不了真挂）。仅在怀疑"慢帧/首编译被短 TdrDelay 误杀"时才做，并记为诊断变量。
- **2A 二分法**：`LARP_D3D12_DRED=1`（↔ 给出 list 停在哪条命令 + 故障 GPU 地址）→ `LARP_BYTE_VIEWS=0` → `LARP_SHADER_REPLACE=0` → `LARP_AGILITY=0`；AMD 另可先试 `series-s`（小 heap/RT 池对比）；更新驱动或换 exe 后建议删 `cache`。
- **2B 编译崩**：最新 AMD 测试版 + 删 cache + `series-s` + 单个 shader 崩溃用 `LARP_LEAVE_OUT=<16位hex>` 跳过。
- 帧率档位：F10/设置里是 15/20/25/30/40/60；`LARP_FRAME_RATE` 环境变量接受 30/40/60 或 1..1000（代码单测 `from_env("frame_rate",…,"144")` 通过）。
- **async compute 已关**：19:03 车日志实写 `recording threads: 8 ... async compute off` ⇒ 本机已在 VODKA #3993 建议的"关 async"状态，没法靠它缓解；今天这次挂起发生在 async off + FG off 下。
- **12-19 网查（子 agent，19:50 回填）**：
  - **本机驱动已是 Adrenalin 26.12.1 WHQL（32.0.32031.5009，2026-12-20 实测；旧记 32.0.32029.2010 更正）**，VODKA #4311/#3993 在 5009 上仍报 `0x887A0006` ⇒ 升级不是解药。
  - **VODKA 0.8.0（12-19 04:17Z）** 把 RDNA4 挂起当修复点：`Guard all DXR committed-triangle ray-query getters behind COMMITTED_TRIANGLE_HIT`（翻译器 + 13 个替换 compute shader 共 38 处；源 #3699 + prune/RGD 分析）；官方 RX 9070 XT 16GB + R7 7700 实测（1440p Series X、FSR Native AA + FSR FG 2x、HDR、BVH Ultra）：**45 分钟市区驾驶+战斗 0 crash / 0 hang / 0 device removal**（峰值显存 13.1/14.1 GB）。0.8.1 只修启动器。
  - **⚠ 更正（20:10 实测本树）**：**我们 main 已有同一机制的守卫**——`LARP_COMMITTED_GUARD`（`INTEL_COMMITTED_GUARD`，Intel 形态位）：翻译器 `rayquery.rs` 把 `Committed*` 读取放进仅 hit 块；20 个替换 compute shader 带 `#ifdef LARP_COMMITTED_GUARD`；默认仅 Intel/Windows 开，但 `intel_form_asked` 允许 `LARP_COMMITTED_GUARD=1` 在**任意 host（含 AMD）强制打开**。VODKA PR #3699 的 8 个 shader 在本树都已有守卫；本树仍有 **34 个**含 committed getter 的 compute shader 没有 `#ifdef`（VODKA 0.8.0 补的是 13 个/38 处，另含翻译器 PR #2060）。⇒ 不用先移植：**Phase 1 先单变量试 `LARP_COMMITTED_GUARD=1`**（首启会按新 key 重翻译/部分重建缓存）；不够再补 34 个里的缺口。
  - **vodka-rdna v1.4.2 #349**：把 12 个替换 shader 的 ray-query hit 数据读取移到 hit test 之后并内置；draw-record 池 20k→40k。**[12-19 20:48 出处更正]**："stock shader 100 次世界加载丢 14 次，guard 后 0/100"（LiquidChrist）出自 **VODKA PR #2060 评论**（机理：空 top-level 地址 0 导致 `CommittedInstanceIndex` 越界约 2 GiB），不是 v1.4.2 发布说明原文。
  - **VODKA #3993**（RX 9070，v0.7.7，4K FSR Q + FG 2x）：0x887A0006 出在 FSR FG fence；关 async compute 后修复（另建议 `LARP_ASYNC_PRELUDE_SPLIT=0`、`LARP_RT_WHOLE=1`）；**#4331**（7900 XTX Linux 0.8.1）关 async 只拉长间隔、FG 关也挂 ⇒ 还有别的挂法。
  - **larpcity**：main 仍 6213361c（05:38Z 后无新提交），无新 tag（仍 rc.2）。关注点：rc.2 的 #2593（`LARP_COPY_ENHANCED_BARRIER` AMD 默认 off）、#6475（shadow query helpers）、#3624（FSR 2x pacing 走 FidelityFX swapchain）——都已在我们的新基线里，旧 82da929b 没有。
- **别用 OptiScaler on Radeon**（文档：device removed 记录、与内置 FG 黑闪）；AFMF 两边文档都不支持。

## 2. 方案原则

1. **单变量**：每车只改一项；变更多项分车跑，否则不能归因（今天 6 车的教训）。
2. **过门（2026-12-20 口径钉死）**：世界内（只认 sessionwatch 正样本 `in the world X fps with Y ms`，标题页 `no second of it in the world` 不算）连续 ≥35 分钟 + in-world fps 采样中位数 ≥25（30 cap 下实测 25–30 为满速波动）+ 无 `0x887A0006`/`0x141`/`amdxc64`/`0xC0000005`/栈溢出；**过门后实例继续跑（kill 健康实例是禁止的）**，直到它自己崩溃/退出或机主叫停，并把过门后的数据也记下。崩溃即记 RVA/异常码/DRED。
3. **生产与取证分离**：生产 exe 去掉探针；探针版留作第二期取证，不混用。
4. **独立目录部署**：不碰现网 `Larp-1.3.0-amd\Larp`；用真复制（**禁用硬链接**——12-19 已踩过穿透）。
5. **发车前必过 `preflight.py`**（显示/WINDOW_AT/resolution 一致、无 wallpaper64 / larp 残留）。

## 3. 阶段 0 — 新生产基线（一次做）

1. **源码**：`albus/prod-wt`（git worktree @ upstream `origin/main` = `6213361c`，12-19 05:38Z）上 `git cherry-pick --no-commit 82da929b`：**已验证自动合并成功**（`crates/larp-gpu/src/pipeline/make.rs`、`crates/larp-shader/src/emit/mod.rs`、`tests/perf_parity.rs` 共 +24/−12，`WINDOWS_AMD_DEFAULTS = true`）。
2. **编译（已完成）**：`cargo build --release -p larp`（`albus/toolchain/env.ps1`）→ 成功（首次 2m02s，加 window-at 后 56s）。已把 `albus/window-at.patch`（`LARP_WINDOW_AT`，之前直开 JMGO 的补丁）无冲突应用到 `crates/larp-hle/src/modules/lifecycle.rs` 并重编。**产物：`albus/prod-wt/target/release/larp.exe`，35,615,744 B，sha16 `B57E32E42107D582`**（full sha256 `B57E32E42107D582733A1DBE3A278614E98C8FD24688A0D74FAB4AF2B46B6D42`；`--help` exit 0；字符串确认含 `LARP_WINDOW_AT`、`LARP_D3D12_DRED`，**不含** `LARP_RING_UAF_PROBE`）。注：新 main 的 `Sent::begin` 仍无我们 84fcbca 的临时护栏（该路径已被 #196 等重构）；未另加。新 main 已含 rc.2 后的 AMD 修复：`LARP_COPY_ENHANCED_BARRIER`（原生 AMD Windows 默认 off，跳过 COPY-queue GLOBAL enhanced barrier，正是 PR #2593 的修复，**82da929b 里没有**）；rc.2 的 #6475（shadow query helpers 不再让 AMD 驱动移除设备）、#3624（FSR 2x pacing 走 AMD FidelityFX swapchain）等。
3. **部署到独立目录** `<Launchers>\Larp-prod\Larp`（Robocopy 真复制；`data\` 里 settings/存档复制；`cache\` 可带——新 main 的 shader/cache key 变了会按新键重建部分；如果首启编译崩就按 2B 处理）。
4. **新 `user.ps1`**：
   ```powershell
   $env:LARP_DISPLAY_MODE = 'borderless'
   $env:LARP_SAFE_MODE = '0'
   $env:LARP_OPT_COPY_BATCH = '0'            # RDNA4 0x887A0006 缓解（12-07 实证），保留
   $env:LARP_D3D12_DRED = '1'                # 取证：再 device removed 时给出命令/地址
   $env:LARP_WINDOW_AT = '5280,0,3840,2160'  # 发车前按 preflight.py 当日布局改
   $env:LARP_DS_TRIGGERS = '1'
   $env:LARP_PROMPTS = 'auto'
   $env:LARP_TRAINER = '1'
   ```
   （不设 `LARP_RING_UAF_PROBE`；删掉无用的 `LARP_WINDOW_AT=4224,0,1280,720`。）
5. **settings.ini**：`resolution = 3840x2160`、`upscaler = fsr`、`upscaler_mode = quality`、`frame_generation = off`、`frame_generator = fsr`、`global_illumination_quality = high`；**删掉 `[layer] borderless = on`**（未知键）。options.ini：`frame_rate = 30`、`stream_budget = default`、`fsr_fg_version = 3.1`。
6. **为什么值**：218 个提交里含大量崩溃/性能修复，代表：`8f2582ea #196`（draw-state/scratch 生命周期）、`441178b1 #286`（dispatch 超 65,535 groups）、`b9311cb9 #275`（present copy 顺序）、`5c252054 #313`、`d8c0d105 #336`（拒非法 descriptor slot）、`c47e03de #324`、`1438ed3a #340`、`cc8ecda8 #327`、`4f0dd247 #323`、`60f796cd #213`（收窄 AMD 编译守卫、Wave32 保持 opt-in）、`86df00ec`（pipeline 重试/编译风暴）、`76a835b5`（commit/页文件压力预留）、`2aae93b7 #198` 等。**ring UAF 不在这 218 条里**。
7. **启动验收（日志 grep）**：`heap_first_lane=true`、`killed pixels leave at the kill`、`LARP_COMPILER_GUARD is on`、`device-removed data on`、`swap chain 3840x2160 on a 3840x2160 monitor`、`display mode: borderless`、无 `SAFE MODE` 段、无 `unknown key`。

## 4. 阶段 1 — 稳定 ≥30 base（每车一变量）

| 车 | 构建/改动 | 过门判据 | 若失败 |
|---|---|---|---|
| 1 | 阶段 0 基线；30 cap；FG off；DRED on；GI high（RT 现状） | 世界内 ≥35 分钟、≥30 fps、无 `0x887A0006`/`0x141`/`amdxc64` | GPU 挂 → 看 DRED（哪条 list/命令/地址、是否 RT/copy queue、时间点）→ 车 2；编译崩 → 标题页等编译完不操作；再崩 `LARP_PRELOAD_THREADS=4`；ring 崩（0xC0000005 chain A/B）→ 记 RVA，换车，不算 Phase 1 失败 |
| 2 | 车 1 + **`LARP_COMMITTED_GUARD=1`**（把 main 里已有的 Intel 形态 RDNA4 ray-query 守卫强制开到 AMD；首启重翻译/部分重建缓存） | 同上 | 转 3 |
| 3 | 车 1 + `LARP_BYTE_VIEWS=0` | 同上 | 转 4 |
| 4 | 车 1 + `LARP_SHADER_REPLACE=0`（首启会重建受影响管线） | 同上 | 转 5 |
| 5 | 车 1 + `LARP_AGILITY=0`（走 Windows 自带 D3D12，同时关 byte-view） | 同上 | 转 6 |
| 6 | 降 GPU 侧压力单变量：`upscaler_mode=balanced`；或 `LARP_RT_WHOLE=1`（VODKA #3993 建议）；或 `global_illumination_quality` high→medium | 同上；同时记画质代价 | 转 7 |
| 7 | 换 VODKA v0.8.1 一车（官方 9070 XT 45 分钟 0 挂），或 vodka-rdna v1.4.2 | 稳定即证明"我方构建/某修复缺失" → 进入 `mainline/BACKPORTS.md` 的缺口补齐（补 34 个未守卫 compute shader 等） | 视为环境/驱动问题（驱动/硬件层再查） |

**系统侧一次性动作**（不占车次，但发车前做）：
- 关 `wallpaper64`（19:20 又自启，占显存 + 合成器；`preflight.py` 会报）。
- 驱动：可选升级 **Adrenalin 26.12.1 WHQL（12-16，32.0.32031.5009）**；但 5009 上 VODKA #4311/#3993 仍复现 0x887A0006 ⇒ 不是解药，升完按车 1 复测。
- **不做 TdrDelay**：`larp tdr --delay 10` 无权威依据、社区意见相反；真挂起只会 2s→10s、整机冻结更久（§1.4）。只在怀疑"慢帧被短 TdrDelay 误杀"时当诊断变量用。
- 页文件保持系统管理；不装 OptiScaler / AFMF / 第三方 FG。
- 新 main 已自带 `LARP_COPY_ENHANCED_BARRIER`（原生 AMD 默认 off，= #2593）；`LARP_OPT_COPY_BATCH=0` 先保留作双保险，等稳定后单独一车试回默认（on）看是否还稳（新 main 的 #2593 应让默认也安全）。

## 5. 阶段 2 — 画质与帧率提升（按序，单变量）

1. **30 → 60 cap**：`$env:LARP_FRAME_RATE = '60'`（或 F10）。验 `frame interval ... 16.667ms`。看 sessionwatch 的 in-world fps：40–55 保留；30–35 说明 CPU 到顶（文档：20–30 正常），保留 60 也无害；<30 回 30。
2. **画质档（GPU 富余，wait 0.0 ms）**：现状 4K 输出 + FSR4 quality（渲染 2560x1440）。逐档试 `upscaler_mode=ultra quality`（≈2960x1664）→ `native`（3840x2160），条件：base 不掉破 30。回落 quality。
3. **FSR 版本/锐化**：默认已是最新 FSR 4.1.2（日志 `runs="4.1.2"`），一般不动；可试 `upscaler_sharpening=0.2–0.4`（主观）。
4. **GI / [untested]**：GI 保持 high（RX 9000 ultra 有伪影）；其余 [untested] 保持 default（别一键 ultra）。
5. **帧生成（最后，孤立变量）**：条件 = 阶段 1 稳 + base ≥45。`frame_generation = 2x`（`frame_generator = fsr`，`fsr_fg_version = 3.1` 已钉）→ 35 分钟门 + 无 `0x887A0006`；不稳立刻回 off。风险依据：AMD 官方建议 base ≥60 才开 FG（<30 避免）；VODKA #4311/#3993 上 9070 系 FSR FG 2x 仍报 device removed；1.3.0 时代 9070 XT 上 FG 3.1/4.0.2 3–5 分钟崩。再进一步才试 `frame_generator = mvfg`（2x–4x，自研、任意卡；画质需目检）。**不碰 OptiScaler。**
6. **若 JMGO 回到 720p 模式**：`resolution=1280x720` + `WINDOW_AT` 对齐；画质可用 1664x936 / 1920x1080 输出由 DWM 下采样到 720p（SSAA）或 720p+FSR4；先跑 preflight。

## 6. 阶段 3 — ring UAF（0xC0000005）才是"彻底不崩"的正事

- 配置改变不了它；它每车随机 40 分钟–3.6 小时（今天 3/6 车）。能做的：勤存档、崩后重启、收集 RVA。
- 现有取证结论：四站点高频（insert/remove 已达 1,048,576 限频下界，prepare/collect 32,768）；4 个 dtor 挂点（vtable[0]）**命中 0**、vtable new 只有 `0x638d530` 一类 → 析构路径不在这些点，需要重新定位真实释放/回收点。
- 路线：取证真实释放点与对象头/generation 字段 → 实现 generation check（析构 unregister+generation++；prepare/collect/job 校验）→ 槽复用单测 → 2–3 小时 soak。

## 7. 回滚 / 记录表

| 步骤 | 变量 | 期望 | 失败回滚 |
|---|---|---|---|
| 0 | 新 main 6213361c + AMD 默认（prod exe） | 启动验收全绿 | 换回 `CA140A78` 备份 |
| 1 | 仅换基线，其他不变 | 35m 世界稳定 | DRED 定位 → 车 2–4 二分 |
| 2.1 | `LARP_FRAME_RATE=60` | base ≥30（目标 40–55） | 改回 30 |
| 2.2 | `upscaler_mode=ultra quality/native` | 画面更清晰、base≥30 | 改回 quality |
| 2.5 | `frame_generation=2x`（fsr） | 显示帧≈2×base、不挂 | 改回 off |
| 任一步 | 0x887A0006/0x141 | — | 立刻回上一档并在报告里写 DRED/时间点 |

## 8. 文件与命令

- 新基线源码：`albus/prod-wt`（worktree @ 6213361c + cherry-pick 82da929b；编译日志 `albus/phase2/prod-build.log`）
- 发车前自检：`python albus/phase2/preflight.py`（显示布局 vs `LARP_WINDOW_AT`/resolution、wallpaper64/larp 残留、最近 WATCHDOG 转储、uptime）
- 显示模式：`python albus/phase2/disp_modes.py`
- 本方案：`albus/TUNING-PLAN-20261219.md`
- 备份 exe：`albus/larp-84fcbca-guard-19E47860.exe`、`albus/larp-82da929b-probe-*.exe` 等；现生产建议先备份 `CA140A78`。

## 9. 已网查回填（12-19 19:50，子 agent）

见 §1.4 的 5 条要点与 §4 的系统动作。仍未查到/仍开放：AMD 官方 FSR FG 基础帧建议原文（第三方引用 gpuopen 的 ≥60）；WATCHDOG 0x141 的权威缓解手段（结论：不建议 TdrDelay 当修复）；larpcity 针对 RDNA4 ray-query 挂起的专门补丁（更正：机制已有 LARP_COMMITTED_GUARD，AMD 默认关；缺口是 34 个未加 #ifdef 的 compute shader）；VODKA 0.8.1 上 9070 XT 长测闭环报告（#4311 维护者让升级复测，截至 12-19 09:14Z 无回音）。
- 备选移植对象：VODKA 0.8.0 的 13 个 ray-query guard 替换 shader（38 处）+ 翻译器守卫，vodka-rdna #349 的 12 个内置替换 shader；BedLarp（larp-amd 4.6，RX 9070 XT 上开发）称 shader 开关在 4K FSR balanced 给 DXIL −9.7%、约 +6% fps，并称"RX 9000 amdxc64 编译崩已在 4.6 修"。
