# larpcity（GTA6 移植层）本机全面调优方案 — i7-12700K + RX 9070 XT 16GB（2026-12-19）

## 任务总账（唯一依据 · 2026-12-20 立）

> **唯一依据声明**：本文件（`docs/TUNING-PLAN.md`，仓库镜像 `mainline/TUNING-PLAN.md`）是全项目唯一任务依据。所有发现、工作、待办必须以 `T-###` 编号登记在本节 §0 总账；§0 之外的文字（§1–§9 原始方案文本、其它 docs、流水、对话）只作证据/背景，不得产生账外事项。编号永不复用。
> **每轮收尾强制**：`python mainline/scripts/plan_status.py --render --note "<本轮摘要>"` 必须 exit 0，把本轮 `DONE/有效` 的**总完成百分比**追加到 §0.4；校验失败不得结束本轮。新发现必须当轮入账（新 `T-###`；不做的记 `CANCELLED` 并写依据）。

### 0.1 口径

- **编号**：`T-001` 起单调递增，永不复用；旧编号（`P1-x`/`P2-x`/`B-xxx`/`D-xxx`/`V-xxx`/车次）保留作交叉引用。
- **字段**：`ID | 组 | 事项 | 优先级 | 状态 | 来源/依据 | 跟踪记录 | 更新`。**跟踪记录必填**（证据路径/提交/车次/命令输出；待办写「待开始/待定/依赖 T-xxx」）。
- **状态**：`DONE`（该事项已完成且有记录；实验类 DONE 只表示已执行并记录，不代表假设成立）· `DOING`（本轮在做）· `NEXT`（队列头，下一轮做）· `TODO`（已排队）· `BLOCKED`（待机主决定或外部依赖，记录列须写明）· `CANCELLED`（明确不做，附决策依据，不计入分母）。
- **优先级**：`P0` 立即（机制/门禁/正确性阻塞）→ `P1` 稳定门与当前主线 → `P2` 画质/帧率/工程改进 → `P3` backport/根治/后续 → `P4` 观察/可选/历史。
- **完成百分比**（`mainline/scripts/plan_status.py` 计算，双口径）：
  - 总完成率 = `DONE / (总数 − CANCELLED)`
  - 加权完成率 = `(DONE + 0.5×DOING) / (总数 − CANCELLED)`
  - 每轮计算，追加记入 §0.4（append-only）。
- **优先级队列**（§0.2 由脚本从总账生成，禁止手改）：按 `P0→P4`、状态 `DOING→NEXT→TODO→BLOCKED→DONE→CANCELLED`、ID 排序；**所有 T-编号必须在队列中**。执行取队列最前的非 DONE/CANCELLED 项；除机主明确指令外不得跳队。
- **发现即入账（R4）**：任何方案外发现 → 同轮新增 `T-###`（已完成则记 DONE 并附证据）；未入账的工作不算项目工作、不计入完成率。历史账外工作已一次性补录（见覆盖审计报告 `docs/AUDIT-20261220-PLAN-COVERAGE.md`）。

### 0.2 优先级队列（脚本生成，勿手改）

<!-- QUEUE:START -->
| # | ID | 优先级 | 状态 | 事项 | 跟踪记录 |
|---|---|---|---|---|---|
| 1 | T-006 | P0 | DONE | car_gate.py fail-closed 门禁 pre/post/watch（dot-source 实测变量、精确故障签名、world-in 正样本、过门后 soak） | albus/car_gate.py；AGENTS 铁律11；RUNBOOK §3 |
| 2 | T-007 | P0 | DONE | 门禁 P0 修复：单变量硬门(car_baseline.json)/fps 门 median≥25/VOID-RING/post pid 路径+日志时效/周期+finally 归档 | albus/car_gate.py；commit 4e8bf2b5；STATUS §10 |
| 3 | T-025 | P0 | DONE | 权威调优方案任务总账机制：T-编号/状态/优先级队列/每轮完成%/plan_status.py 校验 + AGENTS 铁律13 | docs/TUNING-PLAN.md §0；mainline/scripts/plan_status.py；覆盖审计报告 |
| 4 | T-026 | P0 | DONE | 全项目所有轮次对话与工作覆盖审计（用户消息提取、W-115 映射、五条要求逐项核对） | albus/audit-all-rounds-*.md；docs/AUDIT-20261220-PLAN-COVERAGE.md |
| 5 | T-030 | P0 | DONE | 全项目审计报告 REVIEW-20261220（02:00）+ 上轮审计修复推送（4e8bf2b5、ea7d7ef5） | albus/REVIEW-20261220-全面审计与方案评估.md §7；STATUS §10 |
| 6 | T-013 | P1 | DONE | thirdparty 提交级跟踪：thirdparty_watch.py + sources.json 13 repo + --add 随发现随加入 | mainline/scripts/thirdparty_watch.py；mainline/sources.json；TRACKING |
| 7 | T-014 | P1 | DONE | thirdparty 首扫截断修复（per_page=50 单页→分页/详情错误不前进/state 后写/并发）+ 重扫 622 条 | commit 4e8bf2b5；TRACKING；albus/thirdparty-rescan-20261220.log |
| 8 | T-061 | P1 | DONE | 阶段0 生产基线构建与部署：B57E32E4（6213361c+AMD默认+WINDOW_AT）→ Larp-prod | STATUS §2/§3；TUNING-PLAN §3 |
| 9 | T-062 | P1 | DONE | P1-1 首跑（cache 漏搬+边框，主动中断，非崩） | CARS P1-1；memory 12-19 22:00 |
| 10 | T-063 | P1 | DONE | P1-1 重发（borderless 修复成功；GPU 挂起 0x887A0006+WATCHDOG 0x141） | CARS P1-1重发；WATCHDOG-20261219-2242.dmp |
| 11 | T-064 | P1 | DONE | P1-2 首跑（单变量 LARP_COMMITTED_GUARD=1；卡顿主动停止） | CARS P1-2；memory 12-19 23:24 |
| 12 | T-065 | P1 | DONE | P1-2 重发（同 guard=1，热缓存；00:03 BugCheck 0x139 死机） | CARS P1-2重发；fps_22888_233154.csv |
| 13 | T-066 | P1 | DONE | P1-2b（+texture_detail=1 level down；显存未超预算但 00:37 栈溢出） | CARS P1-2b；fps_8936_001429.csv |
| 14 | T-067 | P1 | DONE | P1-2c（原样复跑；01:17:11 世界内≥35min 过门 = B0 基线：guard=1+texture_detail=1） | CARS P1-2c；fps_23368_004130.csv；STATUS §10 |
| 15 | T-069 | P1 | DONE | 决定 P1-3 去留并执行：回退 LARP_BYTE_VIEWS 回 B0，直接转阶段 2 | D-011 已执行：user.ps1←user.ps1.bak-P1-2c-gatepass；car_gate pre READY（diff=0）；DECISIONS D-011 |
| 16 | T-075 | P1 | DONE | 下一车实车验证新门禁逻辑（单变量硬门/fps 门 median≥25/VOID-RING/post pid 路径+日志时效/周期+finally 归档） | 12-20 实车 PID 5588 全流程实跑：pre READY（1 diff）、post PASS（PID 路径=deploy exe、日志 mtime 新于启动、无边框 0x14000000、DISPLAY3、无 SAFE MODE/unknown key）；watch 75min：12:00:09 进世界、12:35:23 过 35min 门、13:14 PASS（292 样本 median 34.9、fps 门 OK、faults/void none、归档 logs/archive/20261220-115909-pid5588）；发现 pre 未检残留 safe-mode.marker → 已补 T-128；退出后已补归档最终日志 |
| 17 | T-100 | P1 | DONE | 上游 rebase：origin/main 08d3ea9956（#454），本地 6213361c 落后 68 提交 | 已完成（D-012）：rebase 12 提交无冲突（含 #371/#412/#372/#373/#347 等 68 提交、无 ring UAF 修复）；新 HEAD 0cdb4947 已强推 github（保护开启前） |
| 18 | T-101 | P1 | DONE | rebase 后重建 exe + 部署 + preflight/门禁 pre（新基线 087E967E 替换 B57E32E4） | 重建 1m45s → 35,860,992B sha256 087E967E…246E；--help rc0/无探针；部署 Larp-prod；preflight OK + pre READY；备份 larp-prod-087E967E.exe；发车复验→T-109 |
| 19 | T-109 | P1 | DONE | rebase 基线 087E967E 实车复验（并入下一车 P2-1 60 cap；新 exe 首启冷编译 ~27min） | 12-20 同车 PID 5588 实跑：087E967E（rebase 08d3ea9956）11:58:55 发车、12:00:09 进世界（热缓存）；世界内 105.5min 至 13:45:40 结束；615 个 sessionwatch 分钟样本 median 34.3 fps / min 26.6 / max 50.3；VRAM 中位 12768/13091 MB；GPU wait 中位 0.0 最大 0.1ms；draws 中位 5729；无故障签名、无 WER/dmp、crashes.log 未更新；退出为外部强杀（D-026），非 exe 回归 |
| 20 | T-068 | P1 | CANCELLED | P1-3（+LARP_BYTE_VIEWS=0；标题页中断）——按 D-011 取消，不续跑 | D-011（03:13 自主决策）：取消；user.ps1 已回退 B0；car_gate pre READY（diff=0）；CARS P1-3；logs/archive/20261220-014239-pid22888/ |
| 21 | T-114 | P2 | DOING | trace 不绑未提交列表构建 AS（直接 trace 只见本列表或已提交的 TLAS 版本） | 03:50 已适配落码 119856cb（rt.rs +211/-3）：Recorded/Earlier/visible_version/earlier_of；structure() 选本列表或已提交版本，无可见版本回落 empty（UNSEEN 计数）；copied/record_jobs 两构造点；报告加 EARLIER_BOUND/UNSEEN；3/3 单测 pass + cargo check rc=0；未入部署 exe 087E967E，实车待后续车；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） |
| 22 | T-146 | P2 | DOING | 15:25 帧率骤降根因判别（GPU 时钟/温度/功耗遥测 + 暂停菜单/同区 quality A/B） | 车2 骤降证据：15:25:21 23.8fps/42ms/5745draws → 15:25:26 16.7/59.9 → 15:25:31 起 5.8fps/172ms/2728draws 并持续到结束 31min；此后帧时 163-188ms 恒定与 draws 2.7k-8.7k 无关；GPU busy 99-100%、prep 4-5ms、GPU wait 0.5→2-3.5ms、无故障/无管线重编译/无驱动事件；显存自身 13.3-13.4GB（16GB 的 82%）不随 collapse 跳变、shared 1.0-1.3GB 平、evict 由 ~800 次/30s 降到 ~205/30s（非 thrash）；超预算自 14:10 已 75min fps 正常 → 排除显存触发。候选：A GPU 时钟/电源/热节流（~4x 恒定 slowdown）；B 场景/特效/超分固定重负载。Windows 内置计数器无 GPU 时钟/温度（只有 GPU Engine/Adapter Memory），需下个开车日：①用 HWiNFO/Adrenalin/GPU-Z CSV 记录 GPU clock/temp/power 与 fps 同步；②复现时按暂停/菜单看帧时是否仍 ~170ms；③同区/类似场景 B1 quality 复测；④记录重启/冷却后的表现。判别前不归因硬件。16:10 工具落实：机主指 E:\新建文件夹\本地磁盘 找到 GPU-Z 2.68.0（Downloads\GPU-Z.2.68.0.exe，11,405,088B，sha256 147d70853cc2f4bc…，TechPowerUp 签名有效），已复制到 albus/tools/GPU-Z.exe；GPU-Z 支持命令行 -log <csv> 记录传感器（核心/显存时钟、温度/热点、显存温度、功耗、风扇、负载）；HWiNFO64/Afterburner/LibreHardwareMonitor 均无；AIDA64 Extreme 6.00（tools\aida64extreme600）过旧不用于 RDNA4。下次开车：GPU-Z.exe -log albus/gpu_watch_<pid>.csv 与 fps_monitor 对齐，骤降前后对比时钟/温度/功耗；12-20 17:03 发车 PID 25244（exe 80FBCE8F B2+R-27 批 T-114/T-118/T-122/T-142/T-135；B1 env 60cap；新 exe 首启冷编译）：GPU-Z `-minimized -log albus/gpu_watch_20261220_1705.csv` 实测在录（17:02:54 起含 GPU Clock/Mem Clock/Temp/HotSpot/Mem Temp/Fan/Load/Mem Used/Power/Voltage/CPU）；fps_monitor 180min 后台；骤降再现时按暂停菜单看帧时是否仍 ~170ms 并记时刻，车后回放 CSV 对照 |
| 23 | T-079 | P2 | BLOCKED | P2-3 upscaler_sharpening 0.2–0.4（主观） | 需发车+目检；等机主开车日 |
| 24 | T-080 | P2 | BLOCKED | P2-4 frame_generation=2x（frame_generator=fsr, fsr_fg_version=3.1；条件 base≥45） | 需发车；条件=Phase 2 稳+base≥45；等机主开车日 |
| 25 | T-081 | P2 | BLOCKED | P2-5 frame_generator=mvfg 2x–6x（自研，画质目检） | 需发车+画质目检；等机主开车日 |
| 26 | T-111 | P2 | BLOCKED | B-005a subrender workers 5→8/auto（env-only test-first：LARP_SUBRENDER_WORKERS=auto） | 需发车（等机主开车日）；subrender.rs 已有实现（默认 BUILT=5） |
| 27 | T-116 | P2 | BLOCKED | Aetos 真硬件 Async Compute 队列 | 需一车 A/B（等机主开车日）；queues.rs:79 COMPUTE_TYPE=DIRECT、allocators.rs:89 |
| 28 | T-015 | P2 | DONE | thirdparty 622 条代码提交逐条 triage 并入 BACKPORTS（原 152 条重点清单不完整） | T-015 完成：三分诊 313+256+53=622（albus/triage-*.md）；结果写入 BACKPORTS「622 条提交级 triage」；新候选 T-110..T-120 |
| 29 | T-019 | P2 | DONE | GitHub Actions 自托管 runner 缺失导致假排队（CI pending / Release integrity queued）处理 | D-013：8 个继承 workflow 已 disabled_manually（API 204）；3 个 queued/pending runs 已取消；仅 mainline-upstream-watch active |
| 30 | T-020 | P2 | DONE | main 分支保护开启（当前未保护，无认证 API 401 不可查） | D-013：PUT 200 / GET 复核 enforce_admins=true、allow_force_pushes=false、allow_deletions=false；无 required checks（直推仍可） |
| 31 | T-077 | P2 | DONE | P2-1 帧率 30→60 cap（LARP_FRAME_RATE=60 / frame_rate=60） | 12-20 同车 PID 5588 单变量 LARP_FRAME_RATE=60 vs B0：世界内 105.5min、615 样本 median 34.3 fps（≥30 样本 509/615=82.8%）、watch 292 样本 median 34.9、p10 28.7、max 50.3；判据 median≥30 达标（落 30-35 档）→ 保留 60，基线 B0→B1 加 LARP_FRAME_RATE=60（D-026）；GPU wait≤0.1ms 为 GPU-bound，未达 40-55 目标区间；回滚用 user.ps1.bak-B0-20261220-1158 |
| 32 | T-078 | P2 | DONE | P2-2 upscaler_mode=ultra quality → native（base 不掉破 30） | 12-20 13:55 发车 ultra quality 档（PID 17840，exe 087E967E，B1 基线；settings.ini 单变量 quality→ultra quality，备份 settings.ini.bak-B1-20261220-1356）；pre READY、post PASS；日志实证 max_render=2960x1664 max_upscale=3840x2160（原 quality 2560x1440）；前 74.4min watch PASS（292 样本 median 25.3 / min 19.8）；15:25:26 起骤降至 6fps 并持续到结束：5.3-5.9 fps / 165-188 ms/frame、8.4-8.7k draws、GPU 3D 引擎 100% busy、GPU wait 2.3-3.9ms、无故障码/无管线重编译/无设备丢失；D-032 更正：超预算约 0.8-1.2GB 自 14:10（世界分钟 14）即持续 75min 而 fps 正常 22-30，物理 16GB 未用满（自身峰值 13.4GB=82%、PC shared 1.0-1.3GB 平、collapse 后 evict 反而减半）→ 显存超预算为软预算背景非触发；骤降 42→172ms 约 4.1x 且恒约 170ms 与 draws 2.7k-8.7k 无关，根因待判（疑 GPU 时钟/热节流或固定重负载，T-146）。终局：世界内 120min，median 23.6 / mean 20.3 / min 5.4 / max 34.2 / >=30 仅 4.2%。15:56:45 机主令停车（CloseMainWindow 优雅退出；launch.ps1 合并 .err、marker 清除）；判不达标 → 回落 quality（settings.ini upscaler_mode 已改回 quality），B1 基线不变；最终日志归档 logs/archive/20261220-135548-pid17840/play.log.final；不再试 native |
| 33 | T-127 | P2 | DONE | 上下文预算治理（每轮 context_guard 门 + 输出限流/子代理 + 检查点 + 项目记忆目录对齐） | 12-20 已落：albus/context_guard.py 读最新 transcript context-usage 实测 255k/512k（50%）、4 次硬压缩、17.3MB/3855 行；根因=压缩后 77k→255k 主要由 conversation（228k）即每轮大工具输出直灌；宿主无按轮上下文门，仅近 512k 硬压，经济模式 enableModelOptimization=false；AGENTS 铁律14 + MEMORY 条目；albus/CONTEXT-CHECKPOINT.md；prod-wt/.workbuddy→父 .workbuddy junction（记忆目录对齐） |
| 34 | T-128 | P2 | DONE | car_gate pre 增查残留 cache/safe-mode.marker（强杀/崩溃后下次启动会请求一次性 Safe Mode；须 LARP_SAFE_MODE=0 显式拒绝或先清 marker） | 发现：P1-2c 与本车均为外部强杀，遗留 cache/safe-mode.marker；本车启动日志 WARN=自动 Safe Mode 请求被 LARP_SAFE_MODE=0 拒绝（否则下一车静默进 Safe Mode 烧一车）。已改 car_gate.py pre：marker 在场打印 INFO + 检查 LARP_SAFE_MODE=0 是否拒绝，否则 FAIL；自测 marker 在场→OK(refused)（pre 仍 READY），marker 已移至 albus/evidence-safe-mode-marker-pid5588-20261220.txt 并复跑 pre |
| 35 | T-133 | P2 | DONE | sync_to_repo 与 GitHub 自动 watch 写回冲突（docs/upstream-status 旧副本会覆盖 mainline 新快照） | 触发：watch workflow push c96af32c 更新 mainline/upstream-status.{md,json} 后运行 sync_to_repo 显示 DIFF 2（docs 3569B 旧 vs repo 3943B 新），若 --apply 会回退新快照。修复：sync_to_repo.py MAPPING 移除 upstream-status.{md,json}（归 repo/动作所有，注释 D-029）；docs 副本回写最新（3943/8309B）；sync dry-run 0 file(s) differ；T-031 手触 dispatch 也已完成（见 T-031 记录） |
| 36 | T-134 | P2 | DONE | thirdparty_watch.py compare≥250 拒绝推进 cursor，tequila v0.5.0 增量 300 条被永久卡住（每日 watch 报错、digest 无 tequila 段） | 12-20 R-19 分诊发现：watch 快照 tequila v0.4.3→v0.5.0 为 300 commits，thirdparty_watch.py:124-126 commits>=250 返回 None refusing to advance head → state 仍 7c09631b53、digest 无 tequila 段。R-21 修复：新增 list_branch_commits 分页（compare total_commits>len 时按分支分页至 total 或 merge_base/prev_head 边界；compare 失败且有 prev_head 时以 prev_head 为边界，不再退回 3 天窗口）；commit_files 加 3 次重试+40s 超时、workers 6→4。验证：py_compile OK；helper 实测 tequila 300 条 67.7s；push 18b43a66 后手触 workflow_dispatch run 50596693262 success → digest 出 recompdev/tequila 284 new code commits (compare-paged)、state head 7c09631b53→5ec53af67f（push e47af7cc），本地已 ff；T-140 分诊启动 |
| 37 | T-070 | P2 | CANCELLED | P1-4 单变量 LARP_SHADER_REPLACE=0 | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 |
| 38 | T-071 | P2 | CANCELLED | P1-5 单变量 LARP_AGILITY=0 | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 |
| 39 | T-072 | P2 | CANCELLED | P1-6 降 GPU 压力单变量（upscaler≥balanced / LARP_RT_WHOLE=1 / GI high→medium 择一） | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 |
| 40 | T-118 | P3 | DOING | sixseven fence u64::MAX 队列进度校验（主机队列依赖/退役地板不得把 removed fence 当已完成） | 03:40 已适配并 cargo check -p larp-gpu --release rc=0：host.rs 新增 queue_progress()，替换 7 处裸 GetCompletedValue（copy wait/order/诊断 sent/has_flights/flights/geometry tile unmap/relay fetch；本树无 tiles_fence 对应点）；代码提交 5cd730ca（host.rs +19/-14），未入部署 exe 087E967E；实车复验待后续独立一车；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） |
| 41 | T-122 | P3 | DOING | LMB v0.6.3 group_derived/bounds：群组索引 LDS 标题上限钳制（本树假设在界内无强制） | 04:22 已落码 52ac8a2c（lower.rs +162/-9）：group_derived（groupId→phi/ALU 闭包，不穿 EXEC 掩码）+ bounds=(标题 LDS dwords, derived)；ds() 对地址寄存器派生自 groupId 的访问逐 dword IULT 夹取，越界读/原子返回 0、写/原子 guard 掉；sub-dword/b32-b128/atomic 路径同 LMB；2 个 group_derived 单测 pass；lib 全套 487 pass/2 fail（两 fail 基线同样复现=既有 GPU warp 问题）；未入部署 exe 087E967E，实车验证待后续车；Cache: FULL（lower.rs 在 sources()→shader cache 全重建）；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） |
| 42 | T-135 | P3 | DOING | Jaxe ee1edaa410：6 组超大 mesh 输出按 OSG1/ISG1 白名单裁未用 TEXCOORD（larp-shader emit/lower.rs+mod.rs ~110 行） | port-candidate 证据最强：本树 lower.rs:12048-12059 仍为同一 shortcut（超 32KiB 仍按线程上限发出、无白名单）；实测本机 created-shaders.bin 6 对 MS/PS hash 全在、OSG1/ISG1 BLAKE3 前 8B id 与 Jaxe 白名单 12/12 一致；Cache FULL（lower.rs/mod.rs 在 sources()，需 blake3 依赖）；部署前按 D-024 先问机主，先离线适配+单测，实车一车验；12-20 R-26 已落码 489d4ca9（GPL-3.0 署名；上游提交 GitHub API 核对 +127/-8 与补丁一致）：lower.rs+mod.rs+host.rs（CreatePipelineState map_err explained）+36 处测试 Parts 字面量补 &[]；unused_mesh_texcoords 白名单 12 ISG1+6 OSG1 id 与上游逐值一致；pixel s.inputs 与 mesh !fits 后 self.s.outputs 同裁；packed_half/input_packs/free 改用原签名 x.inputs/x.outputs；新增 omit_texcoords_tests 与 tests/mesh_outputs.rs（#[ignore]，需 LARP_TEST_SHADER_CACHE+validator+mesh GPU）；验证 cargo check --release rc0（含 --features host 与 mesh_outputs 编译通过 1 ignored）；omit_texcoords_tests 1/1；lib 490 passed/2 failed 均为 WARP 预存（基线同值，compute 路径）；Cache FULL 待部署（按 D-024 先问机主）；12-20 R-27 真缓存+D3D12 集成测试实测通过（6/6 对 translate+validator.validate+host.mesh_pipeline，197MB created-shaders.bin+LARP_DXIL，6.15s）；随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） |
| 43 | T-142 | P3 | DOING | tequila 115680e65b：null-event CPU fence wait 不再 settle 全部在飞 flights（fence.rs/host.rs/queue.rs） | 12-20 16:30 已落码 commit 7b1999f5（adapted tequila 115680e65b, GPL-3.0）：fence.rs 加 Fence.asked（队列 Signal 最高值）、signal_coming=asked>=value、spin_until(20µs)、wait_null_event_with 仅 !signal_coming 时 settle、2ms 分片重查、rewind 在 publish_locked 检测 value<current 时 asked.fetch_min；framewaits::signalled 无条件记录 asked（queue.rs:1086 已调用无需改），host.rs 不改；新增 fence 4 单测+framewaits 1 单测（含 RED 突变验证）。验证：cargo check -p larp-gpu --release rc=0；fence::tests 12/12、framewaits 2/2、late_signal_tests 1/1 通过。Cache NONE；状态 DOING 待重建部署（与 T-114/T-118/T-122 一起，部署前按 D-024 先问机主）后实车验证；12-20 R-27 机主授权重建决策后随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） |
| 44 | T-085 | P3 | TODO | generation check 实现（析构 unregister+gen++；prepare/collect/job 校验） | 待 T-125 活车证相关性后实现：gen 为 mgr+slot*2 的 u16（0x5FA040 分配自增；无独立对象头字段），obj+0x08=(gen16<<16) OR slot；guard 需自建 slot→(obj,id) 影子表，在 release_object 0x4F67B10/分配 0x5FA040 挂点，prepare/collect/job 校验 |
| 45 | T-086 | P3 | TODO | 槽复用单测 | 待开始 |
| 46 | T-087 | P3 | TODO | 2–3 小时 soak 验证（含 ring 不复发判据） | 待开始 |
| 47 | T-089 | P3 | TODO | B-001 剩余：补 34 个未守卫 compute shader 的 LARP_COMMITTED_GUARD #ifdef | 待评估（仅需默认生效/复发时） |
| 48 | T-137 | P3 | TODO | Aetos afc0881be6 early copy uploads（host.rs 提前 small_and_heap_send+signal_copies）evaluate-first | 本树 host.rs:19027/19224-19241/15346 结构似但 small_and_heap_send(number,queue,&mut pre) 签名/前置依赖不同，不能照贴；需按本树重写+env 开关+一车 fps A/B；未证收益前不默认；Aetos 1.9.8 fdcd52ba40(VramGuard/XMA lead) 本树无对应机制→not-vendoring |
| 49 | T-138 | P3 | TODO | Jaxe e758b81ca2 cable mesh 对 opt-in 全局屏障（38ad582f523fd7cf+d42a2d8a9d2c954a） | evaluate-first 条件触发：两 hash 实测在本机 created-shaders.bin #10138/#10139；无 DRED 证据指向该对且 Jaxe 自标实验/可能降 fps → 仅挂起复发且 DRED/日志指到再按 HostList noted_barrier+record_global_on 做 env 一车，不进默认 |
| 50 | T-141 | P3 | TODO | LMB v0.7.0 b6c9fca526：unseen_when_empty（ray-query made.rs 空表判定） | port-candidate：本树 made.rs:484-538 与补丁前上下文逐行一致（implies :372、!some_lane :522）；made.rs 在 sources() lib.rs:101 → Cache FULL；rayquery.rs 半不适用（本树无 committed_corners/synthetic_triangle）；需一车，部署前按 D-024 先问机主 |
| 51 | T-143 | P3 | TODO | LMB v0.7.0 scan_blocks/LDS-reduction（7f487ad4cd+5a59892731，T-122 二阶段） | evaluate-first：本树 grep lds_scan_enabled OR FAST_SCAN_BARRIER_HASHES 0；实测本机 created-shaders.bin 7/7 hash 在（b1317a69b11072be 等 3 个走本树翻译器未替换）；Cache FULL；先确认视觉/性能复现再做 |
| 52 | T-074 | P3 | BLOCKED | 过门后单变量试 LARP_OPT_COPY_BATCH 回默认(on)（验证新 main #2593） | 需发车（单变量）；等机主开车日 |
| 53 | T-076 | P3 | BLOCKED | B0 归因补算：隔离 LARP_COMMITTED_GUARD=1 单独贡献（P1-2c 为 guard+texture_detail 两变量合取） | 需发车对照（单变量）；等机主开车日（非急） |
| 54 | T-110 | P3 | BLOCKED | placed texture 随 pager unmap 驱逐（LARP_PLACED_UNMAP_EVICT=0 兜底；VRAM 泄漏） | 03:40 评估：补丁 75,890B/8 文件/50 hunks；git apply --check 5 文件直接 patch failed；需 Arc<Placed> 所有权重构/stage 批失效/pager free_map 广播/退役队列，不可盲移植 → 降 P3，按本树模型重新设计后再排 |
| 55 | T-112 | P3 | BLOCKED | B-005b cardmem OOM 应急回收 + 单次重试（Adapted from LMB v0.7.0） | 03:40 评估：补丁 15,130B/5 文件/+321-17，依赖 card_pool::trim(0) 与 trim_spill_caches；本树无 card_pool 模块（texheap 为 D3D12MA shim，回收原语仅 keep_empty/drain/mips Store::trim 私有）→ 降 P3，需先设计同步 reclaim 映射 |
| 56 | T-113 | P3 | BLOCKED | freed view slots 两阶段退役 / presents 队列修正 | 03:40 评估：补丁 26,792B/3 文件（slotfree.rs 354 行重写），依赖 submitahead.rs（本树无该模块）与 ordered submission 打点 → 降 P3，需改到本树 Host::submit 路径（slotfree.rs 现 FRAMES=3/LIMIT 65_536） |
| 57 | T-115 | P3 | BLOCKED | paging wait heartbeat（分页等待 50ms 心跳 + 卡外放显存） | 03:50 评估：补丁 24,143B/6 文件；本树 residency.rs 368 行仅 SetResidencyPriority、无 wait_for/heartbeat；descriptor.rs wait_for 是非阻塞排队；无 trim_idle_card_spare/PagingWait/TextureRead；texevents worker 机制相近但需独立设计 → 降 P3/BLOCKED |
| 58 | T-117 | P3 | BLOCKED | Aetos 窄化 legacy buffer 屏障 / Fat LTO 构建对比 | 03:50 初评：补丁 44,533B（barriers.rs +350/-44、host.rs +113、shadow.rs +79、Cargo.toml +3-2）；apply 失败（barriers.rs:80 等）；窄屏障需按本树重写；LTO 仅构建参数（默认 lto=thin；可 env 覆盖隔离 target-dir 离线测 size，fps 需一车 A/B）→ 降 P3/BLOCKED |
| 59 | T-119 | P3 | BLOCKED | vodka DRED 并发/removal reason、clamp 前 flush、流式纹理 2D read 修复 | 03:53 评估：5 补丁均不盲移植——0ed001f0bd 仅 +2 行调用 list.flush_pending_barriers()（本树无该函数，clamp 靠 barriers::Read::widen/Wait::ClampAfter）；65c272daeb 目标 fn read_levels/level_delta（本树 mips.rs 无同名函数，shown_whole 在 complete() 路径）；DRED 三补丁为 host.rs 大改（+137/+208/+39 行，apply 失败；本树 fail 路径 4691 已有 has_dred_report/removal_data，旧 d7baab88/1072b960 已在）→ 降 P3/BLOCKED，DRED 待逐条细核 |
| 60 | T-123 | P3 | BLOCKED | Aetos 1.9.6 resource::texture_layout 分片缓存（纯 perf，本树无缓存） | 04:2x 评估：Aetos resource.rs +140/-7 把 texture_layout 改为返回 Arc<Texture> + 归一 mips(mip_count)+1024 分片缓存；本树返回 owned Texture、7 处调用点需改（copyback/buffers.rs:360、resource.rs:202/3762/3858、texevents.rs:2404/4711）；纯 perf 无热路径实测证据 → 暂不立项/降 P3 BLOCKED |
| 61 | T-124 | P3 | BLOCKED | BedLarp LARP_RDNA_FLOAT 余位（MAX_MIN/LEGACY/FRACT）env-only 一车（不设默认） | 需发车：~275 行；MED3 已有 LARP_FAST_MED3=1；其余位仅 env 试验、绝不设默认（Aetos 实验 shader hang 前例）；等机主开车日 |
| 62 | T-125 | P3 | BLOCKED | ring 释放路径探针活车验证（改挂 0x4F67B10/0x4F67DB0/0x5FA040/0x27ED50 只计数+环形缓冲；证 ring 相关性） | 需发车（取证版 exe，非生产）：不得再挂 vtable slot0（结构性 0 命中）；Fault-site 不在 ring 路径，先证相关性再写 generation guard；等机主开车日 |
| 63 | T-130 | P3 | BLOCKED | VIctory-Bogdy V3.0.0 受控 A/B 对照（独立目录、同机同设置 vs 087E967E/B1） | 核实结论：‘A卡最强’来自社区聚合榜（pcportdb 第1/15：93% score、133 测试、AMD 30.1 fps；portwatch 亦列头部），分数混进度/稳定/画质/帧率且多为 RT on 默认报告，不是同设置受控基准；其 AMD 30.1 与本机 087E967E B1 实测 median 34.3（4K/FSR quality/60cap）口径不同，不能直接判胜负。候选动作：独立目录装 V3.0.0 做一车同场景同设置 A/B（非本项目 exe、不触发本项目缓存；首备可>1h、VRAM~13.4GB），或抽读 GPL-3.0 源码找 AMD 优化点；需机主同意且非游玩窗口，不替换生产 |
| 64 | T-131 | P3 | BLOCKED | AMD 分支/整合启动器受控 A/B 候选：vodka-rdna v1.4.2（官方 GPL-3.0）+ VODKA 0.8.1 / LarpCity 1.4-rc.2 / LMB 0.7.0 | 核实：vodka-rdna 官方=github.com/VGLALALA/vodka-rdna（AMD fork of VODKA；shader 不在仓库，launcher 从 VODKA v0.5.5 release 按 SHA-256 拉取）；最新 v1.4.2（12-19；shader translator+12 replacement shaders 变更→需 Prepare Shaders 一次性重建；官方单卡 RX 7900 XTX 4K/FSR Quality/60cap 同场景 2min：avg 53.8（pre.4 50.8）、5s最低 50.2、峰值显存 10.66GB vs 10.94）→ 与本机场景/口径不同不可直接比；官方警告 AMD 实验性；v1.4.2 含 record pool 40k（本机 087E967E 已有）与 ray-query hit 守卫 12 shader（T-090 已核 12/12 已含）；画面修复 LMB 0.6.3 等可作为后续源码评估候选。候选动作：独立目录做受控 A/B（需机主同意+非游玩窗口，不替换生产），先官方 release+SHA256，不用整合包 |
| 65 | T-010 | P3 | DONE | 证据备份与归档：exe B57E32E4 备份、settings/user.ps1 备份、P1-3 日志归档 | albus/larp-prod-B57E32E4.exe；logs/archive/20261220-014239-pid22888/ |
| 66 | T-011 | P3 | DONE | 上游 watch：upstream_watch.py + GitHub Actions 每日快照 + 03:53 手动刷新（CHANGED 3） | mainline/scripts/upstream_watch.py；mainline/upstream-status.md |
| 67 | T-031 | P3 | DONE | 每日 watch 新版脚本首次自动运行验证（01:17 UTC=09:17 CST） | 12-20 12:00 CST 查：workflow active 但 0 runs；14:15 CST 深查：repo 非 fork、默认分支有 cron 17 1 * * *（09:17 CST）、workflow active → 仍 0 次调度。14:15 手触 workflow_dispatch 实测成功：run 50590076450 全 step success，刷新并 push c96af32c（upstream 快照：vodka-rdna v1.5.0-pre.1 88afe4a5f8 含 XeSS 6x FG #411、tequila v0.5.0、Jaxe v2026.12.19.2、XSEmu、Aetos 1.9.9；thirdparty digest 缩为最新 delta）；本地已 ff 到 c96af32c。14:21:12 CST GitHub 自动 schedule run 50590626681（event=schedule，conclusion=success，push 43f1155a，仅 XSEmu 变化）→ 定时触发已恢复，T-031 收口；经验：新 repo+该 workflow 首次运行前 schedule 不触发，手触一次后恢复（以后每日 09:17 CST 观察延迟/是否稳定） |
| 68 | T-033 | P3 | DONE | 文档漂移清理（VERDICTS V-015 过时、RUNBOOK §5 push 写法、PROJECTS 复查时间等） | 已修：RUNBOOK push 改 HEAD:main + 上游同步改 merge；VERDICTS V-015 注记过时；PROJECTS/TRACKING 复查时间 03:25 |
| 69 | T-054 | P3 | DONE | GPU 挂起类（0x887A0006/WATCHDOG 0x141）归因与 DRED 解读（含 P1-1 重发 22:42） | CARS P1-1重发；DIAGNOSTICS §2；VERDICTS；WATCHDOG-2242.dmp |
| 70 | T-058 | P3 | DONE | title ring UAF chain A/B/C 归因与 RVA/释放点证据链（诊断部分） | VERDICTS；RING-PROBE-DESIGN；CARS；payload1-chains.md |
| 71 | T-084 | P3 | DONE | 真实释放/回收点与对象头 generation 字段取证 | 04:35 静态取证完成（子 agent，独立抽查 RVA/vtable 一致）：dtor 0 命中已证——4 派生 vtable 各 7 槽 slot0 是 deleting dtor（0x5ECDB20/0x38F8B90/0x56A6550/0x57F0230），但 derived1 析构被内联在 release_object 0x4F67B10（全镜像 dtor 函数 0 call/jmp）；释放链 collect 0x4F677A0/关停 0x2E7AC60→remove 0x4F678F0→free_slot 0x4F679F0+清 handles[id]→vtable[5]=0x4F67A50→release_object 0x4F67B10（写回 root vt 0x651D140 + 块还池 [0x7ED0458]，块 0x690×300）；gen 无独立对象头字段：obj+0x08=(gen16<<16) OR slot，gen 在 mgr+slot*2，0x5FA040 分配自增；mgr+0x730 handles[300]/+0x1090 ring[300]/+0x1A04 job 游标；两 manager 全局 [0x7ED0450]/[0x7ED0448]；可 hook：0x4F67B10(7B)/0x4F67A50(5B)/0x4F67D00(6B)/0x4F67DB0(5B)/0x5FA040(7B)/0x27ED50(6B)；未定：三型 fault site 均不在 ring 路径、ring 相关性仍上游假设 → T-125 活车验证 |
| 72 | T-088 | P3 | DONE | B-001 test-first：LARP_COMMITTED_GUARD=1 已在 P1-2c 过门验证 | CARS P1-2c；BACKPORTS B-001 2026-12-20 update |
| 73 | T-090 | P3 | DONE | B-002 vodka-rdna #349：12 个替换 shader hit-test 顺序 | T-015 复核完成：#349 的 12 个 shader 均已在 21 个 guarded shader 内（BACKPORTS B-002 12-20 注），对我方零新增、无需移植；v1.5.0-pre.1 真候选已拆 T-110/113/114/115 |
| 74 | T-091 | P3 | DONE | B-003 BedLarp：shader switches + FG async queue | T-091 评估完成：BedLarp 源码公开 GPL-3.0（HEAD 2b2bba8e，larp-amd 4.6 分叉）；7 项已在基线（amdxc64 cap8+guard make.rs:4003-4015/4905-4914、ADDR_FOLD exact lower.rs:16247、GUARDED=512、NATIVE_F16=1024+探针、FF dedupe draw.rs:4326/4713-4775、mimalloc main.rs:148、BCPack AVX2）；LARP_RDNA_FLOAT 的 MED3 已有 LARP_FAST_MED3=1，余位 MAX_MIN/LEGACY/FRACT 缺 → T-124 env-only P3；HOIST 通用提升缺留档；FG_ASYNC 需真 compute 队列（queues.rs:79 DIRECT）不移植；held presents 先试 LARP_EVEN_PACING=1；同名不同义警告：本树 LARP_ASYNC_COMPUTE=标题补丁、LARP_SHADER_OPT 位序不同（本树 128=HOIST/256=LICM/512=GUARDED/1024=NATIVE_F16） |
| 75 | T-092 | P3 | DONE | B-004 VODKA/vodka-rdna small wins（含 Jaxe #345 draw-record pool null-write 20k→40k） | 复核完成：Jaxe #345 已由上游 #371（5617766a，08d3ea9956 基线）覆盖、record_room.rs 在树内；XeSS FG/DLSS5 需第三方 DLL/实验 → watch only；FSR 版本开关已有 → 无待移植项 |
| 76 | T-093 | P3 | DONE | B-005 tequila：CPU scheduling / pacing | T-015 三分诊/复核完成：拆 B-005a subrender 5→8/auto（env-only，T-111 BLOCKED 等车）、B-005b cardmem OOM（T-112 P3/BLOCKED）、B-005c stall lease（T-120 池）、B-005d 低优先观察；已收口 8e02c817b5/9838dda27f/6477d511cf/10574d6e09 |
| 77 | T-094 | P3 | DONE | B-006 LMB：visual fixes + build/perf ideas | T-120 复核完成（albus/triage-T120-20261220.md）：循环退出守卫折叠已等价（lower.rs folded_latch+latch_next）；perf_flags 三开关本树无此模块；新候选群组索引 LDS 钳制 → T-122、texture_layout 缓存 → T-123；其余 visual 项无待移植（LMB 模型不同） |
| 78 | T-095 | P3 | DONE | B-007 VODKA 0.8.0 other items | 复核完成：LARP_COPY_ENHANCED_BARRIER 已在基线（#2593）、#6475/#3624 已在基线；F10 frame_rate 选项 15/20/25/30/40/60 但 LARP_FRAME_RATE env 经 Target::Field 接受 1..=1000（larp-hle/src/settings.rs:346-351）→ 120 可 env 用、无需改 UI；PS5 Pro preset/F9 实时 FPS 显示为 UX 非目标项，不做 |
| 79 | T-096 | P3 | DONE | B-008 ReVive：copy-queue reorder（已证伪：本树本就不排序）与 PSO cache 思路 | T-096 评估完成（albus/triage-T096-revive-20261220.md）：ReVive +8–12% 是 ordered vs unordered 的 A/B（jaxe 排序后被 ReVive d64150f 默认反转关闭）；本树 host.rs copy_send_refs:15722-15819 无 copy→host wait、copy_queue.Wait 仅 geometry_tiles_send:18076 → 本就 unordered，already-in-baseline、无收益可移植；VICBLOB2 LZ4 PSO pack/IoRing 缺失另立 T-121 |
| 80 | T-099 | P3 | DONE | Backport 优先级重排（review 建议并入 D-006）→ D-014 | D-014：B-008 首 → T-110（VRAM）→ T-111/T-112（CPU）→ T-116/T-117（GPU评估）→ P3；B-004 关闭；B-001 降 P3；B-009/B-010 watch |
| 81 | T-104 | P3 | DONE | 上游/三方新快照复核（vodka-rdna v1.5.0-pre.1、Jaxe v2026.12.19.1、larpcity #454） | 已完成：CHANGED 3 复核；larpcity 08d3ea9956（#371 已随 D-012 纳入）；PROJECTS/BACKPORTS/TRACKING 已更新 |
| 82 | T-120 | P3 | DONE | 评估池：Aetos 1.9.6 小项、PANDIK VRAM pack、LMB v0.6.3 diff、Allan v58–60、tequila stall lease | T-120 评估完成：LMB 5c6340cd22 → 仅 group_derived/bounds 缺失（T-122）、scan_blocks/LDS reduction evaluate-first；Aetos 1e85539c83 → 多数已有、仅 texture_layout 缓存缺失（T-123）；PANDIK 全默认关/0 符号不移植；tequila stall lease 本树无 phase1/2 卡顿证据（留 evaluate-first）；Allan 超集项 grep 0（留档 evaluate-first） |
| 83 | T-126 | P3 | DONE | 第三方启动器/修改器候选池评估：Darner、CNF Larp、LarpCity 正式版/测试版、VODKA、jaxe、Kerosene 修改器 | 机主外部资料摘录（未核实）：Darner=N卡旗舰功能最全；CNF Larp=最稳老牌（options.ini resolution 保持 default）；LarpCity 正式版=社区口碑；LarpCity 测试版=139 改动/首启重译约22min；VODKA=性能向+13%+MFG Unlocker；jaxe=A卡优化；Kerosene=修改器（非移植层，F4/F6 菜单）。待逐项核实来源/许可/分支归属并评估可借鉴项；只作候选参考，未核实前不立项。12-20 机主补充 VIctory-Bogdy 与 portwatch-vi.xyz 排行榜：已核实官方站=git.victorybogdy.com/victory-bogdy/victory-bogdy（旧 git.gtahub.st/ByBogdy/victory-bogdy 仅作历史+Launcher1.8.0，旧 GitHub 址不可用）；GPL-3.0；当前最新 engine V3.0.0 + Launcher 2.2.0（12-20 更新；GTAHub 旧 V2.5.0）；AMD 实测向、NVIDIA experimental、Intel 未验；需 x86-64-v3 CPU（AVX2/BMI2/FMA）；首次准备可>1h；V3.0.0 官方称单 PC 对比 V2.7.0 +14% avg FPS、1% low +5%、VRAM 13.4GB(原12.9)；pcportdb 社区榜第1/15（93% score、133 testers、AMD 30.1 vs NVIDIA 26.2 fps、playable 97%、0.58 crash/h、VRAM 11.9GB/RAM 12GB）；详见 T-130/D-027；12-20 14:10 机主再提供 vodka-rdna 中文工具箱与迈阿密6中文启动器‘也说是A卡最强’→ 核实为 3DM/网盘整合包（非官方），官方内核候选=vodka-rdna v1.4.2 等，见 T-131/T-132/D-028。12-20 R-19 已全部核实（albus/candidate-pool-verify-20261220.md）：0 新立项 0 入池。Darner=GTA HUB TrustNo1/Darner v2026.12.18.02 GPL-3.0 VIctory 系，main 由 larp 1c2a608 机械改名；F1 面板/训练器约100项/手柄+背键/宏属实（未发现脚踏板）、TrustNo1 是维护者非分支；本树已有 mods 加载器+LARP_TRAINER=1。CNF Larp 非独立分支：CNF 原件 1c2a608 存 larpcity stock-original（上游祖先）；SeriesX/键鼠/11语言属 LarpCity，resolution=default 仅旧构建需（README:76 v4+ 已修）；市面带 CNF 名的启动器是第三方。LarpCity 正式版=上游本身（gamingwithhomie 维护；内置 XeSS 不实：docs/frame-generation.md:3 明写不随包发）。测试版=v1.4-rc.2 139 PR/RR/native16/Streamline/约370MB/约22min 属实且本树基线 08d3ea9956 已含（RR settings.rs:485-488；native16 docs/environment-variables.md:244,261；Streamline frame-generation.md:7）。jaxe=GPL-3.0 分支主要 Radeon，RX6000+调优/小显存 Auto/车灯修复/启动器回滚属实，RX7000 原生FP16 未证实，官方仅 AMD。Kerosene=ACDevkit/Kerosene MIT ViceHook 训练器非移植层（F4/F6 热键属实；改枪/物品1627/传送1414/Spooner/中文），不入池。勘误注记已写 PROJECTS.md |
| 84 | T-132 | P3 | DONE | 第三方中文整合启动器/工具箱核实（vodka-rdna中文工具箱、迈阿密6中文启动器、豆姐SuperGTA、小鹭工具箱） | 核实（3DM/网盘第三方分发，非各引擎官方）：① ‘vodka-rdna 中文启动器工具箱 12.18 1.4.2-pre.2’ 是整合包（含运行库+一键启动），基于旧 pre-release；官方现已 v1.4.2 正式版（12-19）+ 试版 1.5.0-pre.1，官方只分发 vodka-rdna-win64.zip+SHA256SUMS.txt；② ‘迈阿密6 中文启动器’=3DM wdh1441 帖（12-19 更新；Quark 网盘），打包 LarpCity 1.4-rc.2+VODKA 0.8.1+Victory Bogdy 2.6+LMB 0.7.0-hotfix2 并改 F10 汉化/热键，加 DLSS5/‘解锁终极版’/6 倍帧生成（均非引擎官方功能，解锁/超倍 FG 属外挂式 mod+法律/ToS 风险）；③ 豆姐 SuperGTA=多内核管理器（github Linehart1995/DoujieHub）；④ 小鹭工具箱=内置 8 核心+运行库+在线更新的整合箱。判定：‘A卡最强’说法指向它们打包的内核而非启动器本身；整合包二进制不可溯源、可能改 DLL/带解锁/网盘来源，不进入生产；只允许官方 core + SHA256；如要试按 T-131 独立目录受控 A/B |
| 85 | T-140 | P3 | DONE | tequila v0.5.0 新 300 条 commit 分诊（与 T-015 旧 256 条 SHA 交集 0，疑 main 重写/重基） | 12-20 15:57 分诊完成（albus/triage-tequila050-20261220.md，112 行）：284 code=130 merge+154 非merge；按区 gpu131/shader126/core11/hle10/other6；非 merge 判定：port-candidate 2（b6c9fca526 LMB unseen_when_empty→T-141；115680e65b fence null-event→T-142）、evaluate-first 4（7f487ad4cd+5a59892731 scan_blocks→T-143；f519449e5c physical_chunks→T-144；5459167605 BCPack/audio→T-145）、already-in-baseline 2（9074d56398 INSERTQ thunk+LARP_WAIT_SPIN_US；a4529ecb06 stream_band saturating_sub）、not-vendoring 146（UI/F9/F10 13、tequila 自有 shaders/replace 56、私有子系统 77）；无 0x887A0006/0x141/ring/amdxc64 新修复；与 T-015 旧 256 条交集 0 |
| 86 | T-073 | P3 | CANCELLED | P1-7 VODKA 0.8.1 对照车（可选） | D-011：可选对照项取消（D-010 翻转条件触发时可重开） |
| 87 | T-097 | P4 | TODO | B-009 Jaxe：AMD RX 6000+ layer（观察/可借鉴） | watch；12-20 R-19 快照增量分诊(albus/watch-delta-triage-20261220.md)：37 条→2 候选(T-135 mesh TEXCOORD 裁/T-136 FSR proxy 守卫)+3 评估(T-137 Aetos/T-138 cable 屏障/T-139 junction 存档)+2 已含基线(dc2f985e3a 10 shader 全在 21 个 COMMITTED_GUARD 内；c4e5cbdb7a 本树 07c93bfb hlsl:3483-3500/3919-3983 已跨 Wave32 合并)+30 not-vendoring；官方 GPL-3.0 Radeon 分支；RX7000 原生 FP16 未证实 |
| 88 | T-098 | P4 | TODO | B-010 XSEmu / 其它 runner（watch only） | watch only；12-20 R-19 增量 5f25da8d3b 仅 runners/catalog.json pins→not-vendoring |
| 89 | T-102 | P4 | TODO | 上游 #2568/#6615/更新核查与邮箱线索持续跟踪（新评论/版本） | 持续；12-20 快照 larpcity 08d3ea9956（#454）未提 ring；vodka-rdna 88afe4a5f8 XeSS 6x 实验 not-vendoring；tequila v0.5.0 300 条 cursor 卡 7c09631b53 见 T-134/T-140 |
| 90 | T-103 | P4 | TODO | 新第三方项目随发现随 --add 入 sources.json（无定时发现） | 持续；--add 机制就绪 |
| 91 | T-129 | P4 | TODO | cache 后台写队列满丢弃 shader cache entry（本车 1 条 25482B，下次启动重译该条） | 本车日志 1 条 WARN：an entry of 25482 bytes was not saved (background writer behind, queue full); 1 dropped so far (expected 0)；未扩大、不影响本车；P4 观察复发，若多车累计再查 background writer 队列容量；12-20 R-19 源码核实：cache.rs:41 WRITER_QUEUE_CAP=1024 + PENDING_BYTES 独立上限，:353 try_send 非阻塞、满时 :358 记 dropped WARN（注释 Sized for cold bursts）属设计内安全丢弃，下次启动重译该条；仅 1 条 25482B，暂不调参，维持 P4 观察复发 |
| 92 | T-136 | P4 | TODO | Jaxe 9ebc3c8c97：FSR proxy Context::make 前后查 GetDeviceRemovedReason 拒绝已移除设备建上下文（fsrfg.rs ~+30 行） | 本树 fsrfg.rs:341-393 无此检查（仅 opt-in LARP_FSR_PROXY 路径 fsrfg.rs:543-547/691 调用）；Cache NONE 低风险，可先离线落码 cargo check+单测，实车仅 opt-in proxy 车顺带覆盖 |
| 93 | T-139 | P4 | TODO | Jaxe 147c9b282b：存档版本扫描支持 junction 链接版（xgamesave.rs） | evaluate-first：本树 xgamesave.rs:324 file_type()?.is_dir() 同样跳过 junction、:367-368 清旧版；仅当同步工具链接存档目录的需求出现再做 |
| 94 | T-144 | P4 | TODO | tequila f519449e5c：physical_chunks 回调/栈 32 缓冲（hooks.rs 部分） | evaluate-first：本树 hooks.rs:1771-1782 physical_chunks 与补丁前一致；dstorage starved 唤醒同构；GlobalTableGate/audio pacer 不适用；Cache NONE |
| 95 | T-145 | P4 | TODO | tequila 5459167605：BCPack AVX2/BC7 + 音频并行（新模块 crates/larp-opus） | evaluate-first：约 7.1k 行新子模块，本树无；仅当纹理/音频加载实测为瓶颈再评估；Cache NONE |
| 96 | T-082 | P4 | BLOCKED | 若 JMGO 回 720p 的配置分支（SSAA / 720p+FSR4，先 preflight） | 条件触发（JMGO 回 720p）；需发车验证 |
| 97 | T-001 | P4 | DONE | 自建工具链（MSVC 14.44+DXC+SDK 10.0.28000；albus/toolchain/env.ps1；cargo 坑）支撑本地构建 | albus/toolchain/env.ps1；STATUS §2 |
| 98 | T-002 | P4 | DONE | 生产/取证分离；独立部署目录真复制（禁硬链接；硬链接穿透事故已断链修复） | DECISIONS D-004；RUNBOOK §2；break_cache_hardlinks.py；STATUS §10 |
| 99 | T-003 | P4 | DONE | 取证 exe 备份不混生产（CA140A78 取证版；旧稳定 82357EAC 不动） | STATUS §3；HISTORY-INDEX |
| 100 | T-004 | P4 | DONE | per-app 音频路由：仅 Larp-prod→JMGO，系统全局默认不动（误改全局已回滚） | albus/route_app_audio.py；MEMORY 音频条；car_gate pre 两项检查 |
| 101 | T-005 | P4 | DONE | 发车安全踩坑固化：Safe Mode 自动接管 / auto_move / wallpaper64（LARP_SAFE_MODE=0、wincheck、发车检查清单） | MEMORY；RUNBOOK；albus/wincheck.py |
| 102 | T-008 | P4 | DONE | fps/GPU wait 10s CSV 监控器（fps_monitor.py；过门后继续采样） | albus/fps_monitor.py；fps_*.csv；CARS |
| 103 | T-009 | P4 | DONE | 窗口验收与 preflight 工具链（wincheck.py / preflight.py / display_modes.py / LARP_WINDOW_AT=577ec8c8） | albus/wincheck.py；gta6-larp-mainline/scripts/preflight.py；STATUS §2 |
| 104 | T-012 | P4 | DONE | 建立 GitHub 仓 phoenixclyde/gta6-larp-mainline + mainline 镜像 + daily workflow | STATUS §1；.github/workflows/mainline-upstream-watch.yml |
| 105 | T-016 | P4 | DONE | GitHub 仓库 public（D-008） | DECISIONS D-008；STATUS §1 |
| 106 | T-017 | P4 | DONE | 分支治理：删本地 main；mainline 唯一工作分支；push github HEAD:main；不建本地 main | AGENTS 铁律6；STATUS §1；README |
| 107 | T-018 | P4 | DONE | 文档权威/镜像机制（D-007 + sync_to_repo.py；公开仓路径脱敏） | DECISIONS D-007；gta6-larp-mainline/scripts/sync_to_repo.py；4e8bf2b5 |
| 108 | T-021 | P4 | DONE | 权威调优方案制定（TUNING-PLAN-20261219 → docs/TUNING-PLAN.md） | docs/TUNING-PLAN.md；albus/TUNING-PLAN-20261219.md |
| 109 | T-022 | P4 | DONE | D-010 不换 VODKA 为基底：VODKA 仅作 backport 来源 + 对照车 | DECISIONS D-010；STATUS §1 |
| 110 | T-023 | P4 | DONE | WorkBuddy UI 分支绑定实测（space_folders 绑 prod-wt 才显示徽标；Worktree 开关避开） | memory 12-19 21:38；STATUS §1 |
| 111 | T-024 | P4 | DONE | prod-wt 交接提示词 handoff-prompt-prod-wt.md + verify_handoff_paths 校验 | albus/handoff-prompt-prod-wt.md；verify_handoff_paths.py |
| 112 | T-027 | P4 | DONE | 记忆/流水治理：AGENTS 铁律 6/11/12、MEMORY 压缩、check_memory Luhn 误报修复 | AGENTS；MEMORY；smart-memory-agent/scripts/check_memory.py |
| 113 | T-028 | P4 | DONE | 系统侧决策：不把 TdrDelay 当修复（D-003）、不升级驱动作 Phase1 前置（D-009，实测已 5009）、不装 OptiScaler/AFMF、页文件不动 | DECISIONS；VERDICTS V-011 |
| 114 | T-029 | P4 | DONE | wallpaper64 关闭与自启管理（preflight/car_gate 检查项） | RUNBOOK；preflight.py |
| 115 | T-032 | P4 | DONE | 工作区根残留归档清理（*.vsix 约 170MB、vsman.bin、vsix_list.json、scan.py、comments2568.txt、issues.txt） | 已归档：10 文件移入 albus/_root-residue-20261220/（MANIFEST.txt；未删）；根目录现仅 .workbuddy/AGENTS/README/albus/gta6-larp-mainline |
| 116 | T-034 | P4 | DONE | 校验器误报处理（S7-009）：check_memory 银行卡误报修复（存档槽位过 Luhn；加首字符+白名单+selftest，0 错误）；误建空目录 12-12-13 核实不存在 | smart-memory-agent/scripts/check_memory.py --selftest；项目校验 0 错误 |
| 117 | T-035 | P4 | DONE | 备份/回滚流程文档化（RUNBOOK 回滚表与 exe 备份路径） | RUNBOOK；STATUS §2/§3 |
| 118 | T-036 | P4 | DONE | 机主授权：上游沟通不必逐次请示、可直接推；口径以陈述事实为主（S1-063/S1-084） | memory 12-11 01:27；12-15 01:14；本总账 |
| 119 | T-037 | P4 | DONE | 文件/路径命名使用英文字符（S1-018）；异常先自行修复再反馈（S1-022） | memory 12-07 22:25；本总账 |
| 120 | T-038 | P4 | DONE | 环境授权：UAC 已关闭，可直接用管理员权限操作（S1-125） | memory 12-19 02:04；本总账 |
| 121 | T-039 | P4 | DONE | 机主放权：自主判断并执行下一步（S7-027/S7-028，12-20 02:32） | memory 12-20；本总账 |
| 122 | T-040 | P4 | DONE | 跨项目偏好：Docker 镜像用南大源（S5-003；属 166/open-webui 异题会话，已入用户级 MEMORY） | 用户级 MEMORY「本机工具」；非本项目范围，仅登记 |
| 123 | T-041 | P4 | DONE | 全轮次其余用户偏好/礼貌用语/异题小会话（S2/S3/S4/S6 等）不构成本项目工作（审计豁免，见覆盖报告 §4） | audit-all-rounds-user-messages-20261220.md §3-§4 |
| 124 | T-042 | P4 | DONE | 早期启动器崩溃诊断与 4.6.x/v1.3.0 调参（12-07~12-09 多车/配置试验：stream_budget/1440p/DRED/COPY_BATCH/amd_leave_out/存档等） | albus/ANALYSIS-崩溃全貌-20261209.md；memory 12-07~12-09 |
| 125 | T-043 | P4 | DONE | 蓝屏族归因（0x1a/0x3b/0xA/0x1000007e、大镖客对照、壁纸嫌疑、推翻旧结论；12-15 机主「不要再问」结案） | albus/UPDATE-20261212-蓝屏定论与v131.md；REVIEW-复盘-20261211.md；memory 12-15 23:09 |
| 126 | T-044 | P4 | DONE | 上游 #2568 根因跟踪与评论上报（credential 修复后 POST 201；二轮 payload1/2） | albus/UPSTREAM-REPORT-2568.md；UPSTREAM-ROUND2-该发什么.md |
| 127 | T-045 | P4 | DONE | umbrella #6615 事实评论/纠错/坐标聚集/证据 payload3–6（12-15） | albus/payload*-6615*.md；analyze_location_cluster.py；cluster_frames.py |
| 128 | T-046 | P4 | DONE | 版本引入评估：v1.3.0 / v1.3.1 / v1.4-rc.1 / v1.4-rc.2 / v1.4 | albus/UPDATE-V14-20261214.md；UPDATE-20261217-rc2.md |
| 129 | T-047 | P4 | DONE | 自修可行性评估（12-14 工具链、c79dee8b 打错靶；结论不建议现在动手） | albus/SELF-FIX-FEASIBILITY-20261214.md；SELF-FIX-FIRST-STEP-20261214.md |
| 130 | T-048 | P4 | DONE | DMCA 451 下架事件、封锁范围核查与 Gitea 迁移/补救方案（12-16） | albus/DMCA-UPDATE-20261216.md；RESCUE-PLAN-20261216.md |
| 131 | T-049 | P4 | DONE | VODKA 同 bug 对照（#2950/#1071）与「是否无解」定案（12-17） | albus/VODKA-HAS-OUR-BUG-20261217.md；VERDICT-IS-IT-UNFIXABLE-20261217.md |
| 132 | T-050 | P4 | DONE | 跨项目对照 / UMA 架构 / 逐项目复审 / 竞品调研（12-13~12-19） | CROSS-PROJECT-ANALYSIS；UMA-ARCH-ANALYSIS；PER-PROJECT-REVIEW；projects-research.md |
| 133 | T-051 | P4 | DONE | 取证/历史分支准备（larp-src 切 84fcbca → larp-amd-local → probe-b3-82da929b） | albus/larp-src；STATUS §1；HISTORY-INDEX |
| 134 | T-052 | P4 | DONE | 取证探针 v1（84fcbca 护栏+探针）与 12-19 前 5 车（ring chain A/B/C、host State::bind、amdxc64） | CARS 12-19 表；CRASH-STATE-BIND-20261219.md；RING-PROBE-DESIGN-20261219.md |
| 135 | T-053 | P4 | DONE | 取证探针 v2（4 挂点计数/下界；CA140A78）与 19:03 挂起车（0x141 硬重启） | RING-PROBE-DESIGN-20261219.md；CARS 车6；WATCHDOG-20261219-1918.dmp |
| 136 | T-055 | P4 | DONE | amdxc64 编译崩归因（12-19 14:53 车） | CARS 车4；DIAGNOSTICS |
| 137 | T-056 | P4 | DONE | BugCheck 0x139 LIST_ENTRY 归因（P1-2 重发死机；显存超预算+refused 2.6TB；KB5077179 口径） | CARS P1-2重发；122026-17859-01.dmp；memory 12-20 |
| 138 | T-057 | P4 | DONE | Rust 线程栈溢出归因（P1-2b；未命名线程、dump 不可写） | CARS P1-2b；memory 12-20 |
| 139 | T-059 | P4 | DONE | 驱动实测 5009 与文档统一更正（原记 2010） | HARDWARE.md；TUNING-PLAN；4e8bf2b5 |
| 140 | T-060 | P4 | DONE | 上游修复定位：#2593 LARP_COPY_ENHANCED_BARRIER、#6475、#3624 已在新基线 | CODE-READ-VERDICT-20261216.md；TUNING-PLAN §3 |
| 141 | T-083 | P4 | DONE | 其余 [untested] 画质项评估（不一键 ultra） | 评估完成：按 §5.4 决策——GI 保持 high（RX 9000 ultra 有伪影）、其余 [untested] 保持 default、不一键 ultra；具体画质档/锐化/FG 已分别由 T-078/T-079/T-080/T-081（BLOCKED 等车）覆盖；无新增单项收益证据前不排 |
| 142 | T-105 | P4 | DONE | thirdparty digest 历史保留策略（当前每次 changed 重写，靠 git 历史） | 决策 D-015：保持「latest delta 重写 + git 历史即归档」，不新增 append 文件（避免仓膨胀）；初次 622 条已另存 albus/thirdparty-digest-prefix-audit 与 triage 报告 |
| 143 | T-106 | P4 | DONE | 权威文档体系搭建（STATUS/CARS/TUNING/RUNBOOK/DIAGNOSTICS/BACKPORTS/DECISIONS/VERDICTS/TRACKING/PROJECTS/GLOSSARY/HARDWARE/HISTORY-INDEX） | gta6-larp-mainline/docs/ |
| 144 | T-107 | P4 | DONE | 历史报告索引 HISTORY-INDEX 维护 | docs/HISTORY-INDEX.md |
| 145 | T-108 | P4 | DONE | 公开仓 README / MAINLINE 状态同步 | albus/prod-wt/README.md；MAINLINE.md |
| 146 | T-121 | P4 | DONE | ReVive 附带项：VICBLOB2 LZ4 PSO 缓存压缩 / IoRing DirectStorage 评估（非 fps 主打） | 实测收口（04:05）：本机 Larp-prod cache/pipelines 两 blob 目录 154,205 文件/175.7MB（A: 79,313 文件 91.2MB，其中 VICBLOB1 79,309 文件 74.6MB≈0.94KB/个、VICMAN 4 文件 16.7MB）；小文件 LZ4 收益有限且需加 lz4 依赖+VICBLOB2 迁移 → 不立项。IoRing：本树已有 dstorage HLE（crates/larp-hle/src/modules/dstorage*.rs、cache/dstorage data.bin 2.7GB）→ 不需要 |
<!-- QUEUE:END -->

### 0.3 本轮进度（脚本生成，勿手改）

<!-- PROGRESS:START -->
Last computed: **2026-12-20 17:04** (by `mainline/scripts/plan_status.py`)

- 总事项: 146（有效 141，取消 5）
- 状态: DONE 99 · DOING 6 · NEXT 0 · TODO 17 · BLOCKED 19 · CANCELLED 5
- **总完成百分比（DONE/有效）: 70.2%**；加权（DONE+0.5·DOING）: 72.3%
- 未完成: DOING 6 / NEXT 0 / TODO 17 / BLOCKED 19
<!-- PROGRESS:END -->

### 0.4 每轮进度历史（append-only，脚本追加）

<!-- HISTORY:START -->
| 轮次 | 计算时间 | DONE/有效 | 总完成百分比 | 本轮摘要 |
|---|---|---|---|---|
| R-20261220-01 | 2026-12-20 03:08 | 65/108 | 60.2% (加权 60.2%) | 建立唯一依据任务总账机制（T-001..T-108；W-115 全映射；五条要求落地；覆盖审计完成） |
| R-20261220-02 | 2026-12-20 03:19 | 72/104 | 69.2% (加权 69.2%) | 自主推进：D-011 取消P1-3回退B0；D-012 rebase 08d3ea9956+重建087E967E部署；D-013 GitHub治理(CI停用/保护)；T-104/T-033 文档复核修正 |
| R-20261220-03 | 2026-12-20 03:31 | 76/115 | 66.1% (加权 66.1%) | T-015 三分诊622完成+新候选T-110..T-120+D-014优先级/D-015；T-032根残留归档；今日不开车→车项标BLOCKED |
| R-20261220-04 | 2026-12-20 03:41 | 76/115 | 66.1% (加权 66.5%) | R-04 离线推进：T-110/112/113 实测不可直接移植降 P3/BLOCKED(D-016)；T-114/115/117 初评留 P2；T-118 适配落码 5cd730ca(cargo check pass，未入部署 exe，DOING) |
| R-20261220-05 | 2026-12-20 03:50 | 76/115 | 66.1% (加权 67.0%) | R-05 离线：T-114 适配落码 119856cb(rt.rs 可见性，3/3 单测 pass，未入部署 exe，DOING)；T-115/T-117 评估降 P3/BLOCKED(D-018) |
| R-20261220-06 | 2026-12-20 04:00 | 82/118 | 69.5% (加权 70.3%) | R-06 离线：T-096 ReVive 已证伪(本树本就不排序)/T-120 评估池收口→新增 T-121/T-122/T-123；T-090/092/093/094/096/120 关闭；T-119 降 BLOCKED；D-019 |
| R-20261220-07 | 2026-12-20 04:10 | 84/119 | 70.6% (加权 71.8%) | R-07 离线：T-091 BedLarp 评估(7项已在基线，RDNA_FLOAT余位→T-124 env-only)；T-121 VICBLOB2/IoRing 实测收口(缓存175.7MB/154k小文件→不立项)；T-122 LMB bounds 设计完成(DOING)；D-020 |
| R-20261220-08 | 2026-12-20 04:19 | 84/119 | 70.6% (加权 71.8%) | R-08 离线：T-122 落码 52ac8a2c(lower.rs group_derived+bounds 夹取，+162/-9；2 单测 pass，lib 487/2 既有失败；Cache FULL；未入部署 exe；D-021) |
| R-20261220-09 | 2026-12-20 04:22 | 85/119 | 71.4% (加权 72.7%) | R-09 离线：T-095 收口(120fps 可 env)；T-123 评估降 P3/BLOCKED(Aetos 需改 Arc+7 调用点，纯 perf 无热点)；cargo check -p larp rc=0 复核组合编译；D-022 |
| R-20261220-10 | 2026-12-20 04:36 | 87/120 | 72.5% (加权 73.8%) | R-10 离线：T-084 ring 静态取证完成(release_object 0x4F67B10/gen 布局；dtor 0 命中解释)+新增 T-125 活车探针(BLOCKED)；T-083 收口；D-023 |
| R-20261220-11 | 2026-12-20 12:15 | 87/121 | 71.9% (加权 74.4%) | R-11 发车 P2-1：PID5588/087E967E 单变量 LARP_FRAME_RATE=60；T-075/T-109/T-077 DOING；新增 T-126 第三方候选池；规则 D-024 全量重编译前先问 |
| R-20261220-12 | 2026-12-20 12:38 | 88/122 | 72.1% (加权 74.6%) | R-12 上下文治理：新增 context_guard.py 预算门+AGENTS 铁律14+检查点+记忆目录 junction（T-127 DONE，D-025）；P2-1 车世界内过 35min、median 34.4，soak 继续 |
| R-20261220-13 | 2026-12-20 13:51 | 92/124 | 74.2% (加权 75.4%) | R-13 车1(PID5588)结束：T-075/T-109/T-077 DONE；P2-1 median 34.3≥30 保留60→B1；退出=外部强杀非崩溃(D-026)；+T-128 pre安全mode marker检查 +T-129 cache丢1条WARN |
| R-20261220-14 | 2026-12-20 13:55 | 92/124 | 74.2% (加权 75.8%) | R-14 P2-2 发车：PID17840/087E967E/B1，settings.ini 单变量 upscaler_mode quality→ultra quality（实证 max_render=2960x1664）；T-078 DOING；pre READY/post PASS |
| R-20261220-15 | 2026-12-20 14:08 | 92/125 | 73.6% (加权 75.2%) | R-15 机主提供 VIctory-Bogdy/portwatch：核实官方站与 V3.0.0+L2.2.0、pcportdb 第1/15 但非受控基准，新增 T-130 A/B 候选(BLOCKED)+D-027；P2-2 车中段 25-29fps 观察 |
| R-20261220-16 | 2026-12-20 14:10 | 93/127 | 73.2% (加权 74.8%) | R-16 机主提供 vodka-rdna中文工具箱/迈阿密6启动器：核实为3DM/网盘整合包非官方；官方 vodka-rdna v1.4.2(12-19,GPL-3.0,需一次Prepare Shaders)+LarpCity1.4rc2/VODKA0.8.1/LMB0.7.0 → T-131 A/B候选(BLOCKED)+T-132整合包核实(DONE)+D-028 |
| R-20261220-17 | 2026-12-20 14:17 | 94/128 | 73.4% (加权 75.0%) | R-17 T-031 watch 手触 dispatch 实测成功(run 50590076450→push c96af32c)：upstream 快照刷新(vodka-rdna 88afe4a5f8/XeSS 6x FG#411、tequila0.5.0、Jaxe、XSEmu、Aetos1.9.9)；首次定时 0 runs 待12-21复验；新增 T-133 sync_to_repo 不再覆盖 repo 拥有的 upstream-status(D-029) |
| R-20261220-18 | 2026-12-20 14:18 | 94/128 | 73.4% (加权 75.0%) | R-17 T-031 watch 手触 dispatch 实测成功(run 50590076450→push c96af32c)：upstream 快照刷新；首次定时 0 runs 待12-21复验；T-133 sync_to_repo 不再覆盖 repo 拥有的 upstream-status(D-029)；账本重排复原编号(T-127上下文/T-128gate/T-129cache/T-130Bogdy/T-131vodka/T-132整合/T-133sync) |
| R-20261220-19 | 2026-12-20 14:53 | 95/135 | 70.4% (加权 71.9%) | R-19 车中离线：watch 增量分诊(Jaxe37/Aetos2/vodka-rdna/XSEmu/tequila v0.5.0 300条) + T-126 候选池核实DONE(0立项) + 新增 T-134..T-140（watch cursor卡死P2、mesh TEXCOORD白名单、FSR守卫、Aetos early copy、cable屏障、junction存档、tequila300分诊）D-030 |
| R-20261220-20 | 2026-12-20 14:55 | 96/135 | 71.1% (加权 72.6%) | R-20 T-031 收口：14:21 CST 自动 schedule run 50590626681 success(推 43f1155a，仅 XSEmu 变化)；首次手触后定时恢复；R-19 docs 已 rebase 到 43f1155a 并 push df1a778f |
| R-20261220-21 | 2026-12-20 15:32 | 97/135 | 71.9% (加权 73.3%) | R-21 T-134 DONE：thirdparty_watch 分页+重试修复(18b43a66)，手触 run 50596693262 success 出 tequila 284 code commits (compare-paged)、state 推进 5ec53af67f；T-140 tequila0.5.0 分诊进行中 |
| R-20261220-22 | 2026-12-20 15:57 | 99/140 | 70.7% (加权 71.8%) | R-22 车2(P2-2 PID17840)结束+停车：ultra quality 15:25 起骤降至 6fps(VRAM超预算13371/12547+GPU100%)、120min median23.6→判FAIL回落quality已改回；T-078 DONE；T-140 tequila 284条分诊完成(DONE)新增 T-141..T-145(D-031) |
| R-20261220-23 | 2026-12-20 16:02 | 99/141 | 70.2% (加权 71.3%) | R-23 更正：D-032 显存超预算非15:25骤降触发(14:10即超75min而fps正常22-30;13.4GB/16GB,shared平,evict减半)；骤降~4.1x恒170ms与draws无关→新增T-146根因判别(GPU时钟/温度遥测+暂停/同区A/B)；更正T-078/CARS/D-031 |
| R-20261220-24 | 2026-12-20 16:10 | 99/141 | 70.2% (加权 71.3%) | R-24 T-146 工具落实：E盘找到 GPU-Z 2.68.0（签名有效）复制 albus/tools/GPU-Z.exe（-log CSV 记时钟/温度/功耗）；无 HWiNFO；AIDA64 6.00 过旧；下次开车遥测判别 |
| R-20261220-25 | 2026-12-20 16:29 | 99/141 | 70.2% (加权 71.6%) | R-25 T-142 落码 7b1999f5：tequila 115680e65b null-event fence wait 抑制无谓 settle（fence.asked/signal_coming/spin_until/rewind；framewaits::signalled 记录）；check+单测12/2/1全过，Cache NONE，DOING 待部署实车 |
| R-20261220-26 | 2026-12-20 16:49 | 99/141 | 70.2% (加权 72.0%) | R-26 T-135 落码 489d4ca9：Jaxe ee1edaa410 超大 mesh 输出按 OSG1/ISG1 白名单裁未用 TEXCOORD（lower.rs/mod.rs/host.rs，单测+集成测试编译通过，Cache FULL，DOING 待部署问机主+实车） |
| R-20261220-27 | 2026-12-20 16:59 | 99/141 | 70.2% (加权 72.0%) | R-27 机主授权重建：T-135 真缓存集成测试 6/6；批量重建部署 exe 80FBCE8F（T-114/T-118/T-122/T-142/T-135）到 Larp-prod，基线 B2，car_gate pre READY，待实车 |
| R-20261220-28 | 2026-12-20 17:04 | 99/141 | 70.2% (加权 72.3%) | R-28 发车实车 P2-3/PID 25244：exe 80FBCE8F（B2，含 T-114/T-118/T-122/T-142/T-135）首次实车+首启冷编译；post PASS，watch 75min+fps_monitor 180min 后台；T-146 GPU-Z CSV 遥测在录（albus/gpu_watch_20261220_1705.csv）；T-146→DOING |
<!-- HISTORY:END -->

### 0.5 总账（唯一台账，按编号）

<!-- LEDGER:START -->
| ID | 组 | 事项 | 优先级 | 状态 | 来源/依据 | 跟踪记录 | 更新 |
|---|---|---|---|---|---|---|---|
| T-001 | 基建 | 自建工具链（MSVC 14.44+DXC+SDK 10.0.28000；albus/toolchain/env.ps1；cargo 坑）支撑本地构建 | P4 | DONE | W-014,W-036,W-070,W-072 | albus/toolchain/env.ps1；STATUS §2 | 2026-12-20 |
| T-002 | 基建 | 生产/取证分离；独立部署目录真复制（禁硬链接；硬链接穿透事故已断链修复） | P4 | DONE | W-076；D-004 | DECISIONS D-004；RUNBOOK §2；break_cache_hardlinks.py；STATUS §10 | 2026-12-20 |
| T-003 | 基建 | 取证 exe 备份不混生产（CA140A78 取证版；旧稳定 82357EAC 不动） | P4 | DONE | 12-19 部署 | STATUS §3；HISTORY-INDEX | 2026-12-20 |
| T-004 | 基建 | per-app 音频路由：仅 Larp-prod→JMGO，系统全局默认不动（误改全局已回滚） | P4 | DONE | W-098 | albus/route_app_audio.py；MEMORY 音频条；car_gate pre 两项检查 | 2026-12-20 |
| T-005 | 基建 | 发车安全踩坑固化：Safe Mode 自动接管 / auto_move / wallpaper64（LARP_SAFE_MODE=0、wincheck、发车检查清单） | P4 | DONE | W-079 | MEMORY；RUNBOOK；albus/wincheck.py | 2026-12-20 |
| T-006 | 基建 | car_gate.py fail-closed 门禁 pre/post/watch（dot-source 实测变量、精确故障签名、world-in 正样本、过门后 soak） | P0 | DONE | W-095,W-096 | albus/car_gate.py；AGENTS 铁律11；RUNBOOK §3 | 2026-12-20 |
| T-007 | 基建 | 门禁 P0 修复：单变量硬门(car_baseline.json)/fps 门 median≥25/VOID-RING/post pid 路径+日志时效/周期+finally 归档 | P0 | DONE | W-108 | albus/car_gate.py；commit 4e8bf2b5；STATUS §10 | 2026-12-20 |
| T-008 | 基建 | fps/GPU wait 10s CSV 监控器（fps_monitor.py；过门后继续采样） | P4 | DONE | W-100 | albus/fps_monitor.py；fps_*.csv；CARS | 2026-12-20 |
| T-009 | 基建 | 窗口验收与 preflight 工具链（wincheck.py / preflight.py / display_modes.py / LARP_WINDOW_AT=577ec8c8） | P4 | DONE | W-022,W-023,W-083 | albus/wincheck.py；gta6-larp-mainline/scripts/preflight.py；STATUS §2 | 2026-12-20 |
| T-010 | 基建 | 证据备份与归档：exe B57E32E4 备份、settings/user.ps1 备份、P1-3 日志归档 | P3 | DONE | 12-20 审计 | albus/larp-prod-B57E32E4.exe；logs/archive/20261220-014239-pid22888/ | 2026-12-20 |
| T-011 | 基建 | 上游 watch：upstream_watch.py + GitHub Actions 每日快照 + 03:53 手动刷新（CHANGED 3） | P3 | DONE | W-110 | mainline/scripts/upstream_watch.py；mainline/upstream-status.md | 2026-12-20 |
| T-012 | 基建 | 建立 GitHub 仓 phoenixclyde/gta6-larp-mainline + mainline 镜像 + daily workflow | P4 | DONE | W-089 | STATUS §1；.github/workflows/mainline-upstream-watch.yml | 2026-12-20 |
| T-013 | 基建 | thirdparty 提交级跟踪：thirdparty_watch.py + sources.json 13 repo + --add 随发现随加入 | P1 | DONE | W-107 | mainline/scripts/thirdparty_watch.py；mainline/sources.json；TRACKING | 2026-12-20 |
| T-014 | 基建 | thirdparty 首扫截断修复（per_page=50 单页→分页/详情错误不前进/state 后写/并发）+ 重扫 622 条 | P1 | DONE | W-108,W-113 | commit 4e8bf2b5；TRACKING；albus/thirdparty-rescan-20261220.log | 2026-12-20 |
| T-015 | 基建 | thirdparty 622 条代码提交逐条 triage 并入 BACKPORTS（原 152 条重点清单不完整） | P2 | DONE | W-113 | T-015 完成：三分诊 313+256+53=622（albus/triage-*.md）；结果写入 BACKPORTS「622 条提交级 triage」；新候选 T-110..T-120 | 2026-12-20 |
| T-016 | 基建 | GitHub 仓库 public（D-008） | P4 | DONE | W-091 | DECISIONS D-008；STATUS §1 | 2026-12-20 |
| T-017 | 基建 | 分支治理：删本地 main；mainline 唯一工作分支；push github HEAD:main；不建本地 main | P4 | DONE | W-105 | AGENTS 铁律6；STATUS §1；README | 2026-12-20 |
| T-018 | 基建 | 文档权威/镜像机制（D-007 + sync_to_repo.py；公开仓路径脱敏） | P4 | DONE | W-090,W-108 | DECISIONS D-007；gta6-larp-mainline/scripts/sync_to_repo.py；4e8bf2b5 | 2026-12-20 |
| T-019 | 基建 | GitHub Actions 自托管 runner 缺失导致假排队（CI pending / Release integrity queued）处理 | P2 | DONE | W-111 | D-013：8 个继承 workflow 已 disabled_manually（API 204）；3 个 queued/pending runs 已取消；仅 mainline-upstream-watch active | 2026-12-20 |
| T-020 | 基建 | main 分支保护开启（当前未保护，无认证 API 401 不可查） | P2 | DONE | W-112 | D-013：PUT 200 / GET 复核 enforce_admins=true、allow_force_pushes=false、allow_deletions=false；无 required checks（直推仍可） | 2026-12-20 |
| T-021 | 基建 | 权威调优方案制定（TUNING-PLAN-20261219 → docs/TUNING-PLAN.md） | P4 | DONE | W-087 | docs/TUNING-PLAN.md；albus/TUNING-PLAN-20261219.md | 2026-12-20 |
| T-022 | 基建 | D-010 不换 VODKA 为基底：VODKA 仅作 backport 来源 + 对照车 | P4 | DONE | W-092 | DECISIONS D-010；STATUS §1 | 2026-12-20 |
| T-023 | 基建 | WorkBuddy UI 分支绑定实测（space_folders 绑 prod-wt 才显示徽标；Worktree 开关避开） | P4 | DONE | W-093 | memory 12-19 21:38；STATUS §1 | 2026-12-20 |
| T-024 | 基建 | prod-wt 交接提示词 handoff-prompt-prod-wt.md + verify_handoff_paths 校验 | P4 | DONE | W-094 | albus/handoff-prompt-prod-wt.md；verify_handoff_paths.py | 2026-12-20 |
| T-025 | 基建 | 权威调优方案任务总账机制：T-编号/状态/优先级队列/每轮完成%/plan_status.py 校验 + AGENTS 铁律13 | P0 | DONE | 12-20 本轮指令 | docs/TUNING-PLAN.md §0；mainline/scripts/plan_status.py；覆盖审计报告 | 2026-12-20 |
| T-026 | 基建 | 全项目所有轮次对话与工作覆盖审计（用户消息提取、W-115 映射、五条要求逐项核对） | P0 | DONE | 12-20 本轮指令 | albus/audit-all-rounds-*.md；docs/AUDIT-20261220-PLAN-COVERAGE.md | 2026-12-20 |
| T-027 | 基建 | 记忆/流水治理：AGENTS 铁律 6/11/12、MEMORY 压缩、check_memory Luhn 误报修复 | P4 | DONE | 12-19~20 规则 | AGENTS；MEMORY；smart-memory-agent/scripts/check_memory.py | 2026-12-20 |
| T-028 | 基建 | 系统侧决策：不把 TdrDelay 当修复（D-003）、不升级驱动作 Phase1 前置（D-009，实测已 5009）、不装 OptiScaler/AFMF、页文件不动 | P4 | DONE | W-012；D-003/D-009；V-011 | DECISIONS；VERDICTS V-011 | 2026-12-20 |
| T-029 | 基建 | wallpaper64 关闭与自启管理（preflight/car_gate 检查项） | P4 | DONE | W-022,W-044,W-079 | RUNBOOK；preflight.py | 2026-12-20 |
| T-030 | 基建 | 全项目审计报告 REVIEW-20261220（02:00）+ 上轮审计修复推送（4e8bf2b5、ea7d7ef5） | P0 | DONE | W-106,W-108 | albus/REVIEW-20261220-全面审计与方案评估.md §7；STATUS §10 | 2026-12-20 |
| T-031 | 基建 | 每日 watch 新版脚本首次自动运行验证（01:17 UTC=09:17 CST） | P3 | DONE | 12-20 机制上线 | 12-20 12:00 CST 查：workflow active 但 0 runs；14:15 CST 深查：repo 非 fork、默认分支有 cron 17 1 * * *（09:17 CST）、workflow active → 仍 0 次调度。14:15 手触 workflow_dispatch 实测成功：run 50590076450 全 step success，刷新并 push c96af32c（upstream 快照：vodka-rdna v1.5.0-pre.1 88afe4a5f8 含 XeSS 6x FG #411、tequila v0.5.0、Jaxe v2026.12.19.2、XSEmu、Aetos 1.9.9；thirdparty digest 缩为最新 delta）；本地已 ff 到 c96af32c。14:21:12 CST GitHub 自动 schedule run 50590626681（event=schedule，conclusion=success，push 43f1155a，仅 XSEmu 变化）→ 定时触发已恢复，T-031 收口；经验：新 repo+该 workflow 首次运行前 schedule 不触发，手触一次后恢复（以后每日 09:17 CST 观察延迟/是否稳定） | 2026-12-20 |
| T-032 | 基建 | 工作区根残留归档清理（*.vsix 约 170MB、vsman.bin、vsix_list.json、scan.py、comments2568.txt、issues.txt） | P4 | DONE | W-115 | 已归档：10 文件移入 albus/_root-residue-20261220/（MANIFEST.txt；未删）；根目录现仅 .workbuddy/AGENTS/README/albus/gta6-larp-mainline | 2026-12-20 |
| T-033 | 基建 | 文档漂移清理（VERDICTS V-015 过时、RUNBOOK §5 push 写法、PROJECTS 复查时间等） | P3 | DONE | 审计 §4.2 | 已修：RUNBOOK push 改 HEAD:main + 上游同步改 merge；VERDICTS V-015 注记过时；PROJECTS/TRACKING 复查时间 03:25 | 2026-12-20 |
| T-034 | 基建 | 校验器误报处理（S7-009）：check_memory 银行卡误报修复（存档槽位过 Luhn；加首字符+白名单+selftest，0 错误）；误建空目录 12-12-13 核实不存在 | P4 | DONE | S7-009 | smart-memory-agent/scripts/check_memory.py --selftest；项目校验 0 错误 | 2026-12-20 |
| T-035 | 基建 | 备份/回滚流程文档化（RUNBOOK 回滚表与 exe 备份路径） | P4 | DONE | 12-19 RUNBOOK | RUNBOOK；STATUS §2/§3 | 2026-12-20 |
| T-036 | 规程 | 机主授权：上游沟通不必逐次请示、可直接推；口径以陈述事实为主（S1-063/S1-084） | P4 | DONE | S1-063,S1-084 | memory 12-11 01:27；12-15 01:14；本总账 | 2026-12-20 |
| T-037 | 规程 | 文件/路径命名使用英文字符（S1-018）；异常先自行修复再反馈（S1-022） | P4 | DONE | S1-018,S1-022 | memory 12-07 22:25；本总账 | 2026-12-20 |
| T-038 | 规程 | 环境授权：UAC 已关闭，可直接用管理员权限操作（S1-125） | P4 | DONE | S1-125 | memory 12-19 02:04；本总账 | 2026-12-20 |
| T-039 | 规程 | 机主放权：自主判断并执行下一步（S7-027/S7-028，12-20 02:32） | P4 | DONE | S7-027,S7-028 | memory 12-20；本总账 | 2026-12-20 |
| T-040 | 规程 | 跨项目偏好：Docker 镜像用南大源（S5-003；属 166/open-webui 异题会话，已入用户级 MEMORY） | P4 | DONE | S5-003 | 用户级 MEMORY「本机工具」；非本项目范围，仅登记 | 2026-12-20 |
| T-041 | 规程 | 全轮次其余用户偏好/礼貌用语/异题小会话（S2/S3/S4/S6 等）不构成本项目工作（审计豁免，见覆盖报告 §4） | P4 | DONE | S2,S3,S4,S6 及 E 类 | audit-all-rounds-user-messages-20261220.md §3-§4 | 2026-12-20 |
| T-042 | 诊断 | 早期启动器崩溃诊断与 4.6.x/v1.3.0 调参（12-07~12-09 多车/配置试验：stream_budget/1440p/DRED/COPY_BATCH/amd_leave_out/存档等） | P4 | DONE | W-001,W-002,W-003,W-004,W-006,W-007,W-008,W-010,W-011,W-012,W-015,W-016,W-020,W-021,W-024,W-025,W-026,W-027,W-029,W-030,W-031,W-032,W-033,W-035 | albus/ANALYSIS-崩溃全貌-20261209.md；memory 12-07~12-09 | 2026-12-20 |
| T-043 | 诊断 | 蓝屏族归因（0x1a/0x3b/0xA/0x1000007e、大镖客对照、壁纸嫌疑、推翻旧结论；12-15 机主「不要再问」结案） | P4 | DONE | W-005,W-009,W-013,W-017,W-018,W-019,W-034,W-039,W-041,W-043,W-044,W-056 | albus/UPDATE-20261212-蓝屏定论与v131.md；REVIEW-复盘-20261211.md；memory 12-15 23:09 | 2026-12-20 |
| T-044 | 诊断 | 上游 #2568 根因跟踪与评论上报（credential 修复后 POST 201；二轮 payload1/2） | P4 | DONE | W-028,W-037,W-038,W-045 | albus/UPSTREAM-REPORT-2568.md；UPSTREAM-ROUND2-该发什么.md | 2026-12-20 |
| T-045 | 诊断 | umbrella #6615 事实评论/纠错/坐标聚集/证据 payload3–6（12-15） | P4 | DONE | W-049,W-050,W-051,W-052,W-053,W-054,W-055,W-058 | albus/payload*-6615*.md；analyze_location_cluster.py；cluster_frames.py | 2026-12-20 |
| T-046 | 诊断 | 版本引入评估：v1.3.0 / v1.3.1 / v1.4-rc.1 / v1.4-rc.2 / v1.4 | P4 | DONE | W-030,W-042,W-062,W-064 | albus/UPDATE-V14-20261214.md；UPDATE-20261217-rc2.md | 2026-12-20 |
| T-047 | 诊断 | 自修可行性评估（12-14 工具链、c79dee8b 打错靶；结论不建议现在动手） | P4 | DONE | W-048,W-057 | albus/SELF-FIX-FEASIBILITY-20261214.md；SELF-FIX-FIRST-STEP-20261214.md | 2026-12-20 |
| T-048 | 诊断 | DMCA 451 下架事件、封锁范围核查与 Gitea 迁移/补救方案（12-16） | P4 | DONE | W-060,W-061 | albus/DMCA-UPDATE-20261216.md；RESCUE-PLAN-20261216.md | 2026-12-20 |
| T-049 | 诊断 | VODKA 同 bug 对照（#2950/#1071）与「是否无解」定案（12-17） | P4 | DONE | W-065,W-066 | albus/VODKA-HAS-OUR-BUG-20261217.md；VERDICT-IS-IT-UNFIXABLE-20261217.md | 2026-12-20 |
| T-050 | 诊断 | 跨项目对照 / UMA 架构 / 逐项目复审 / 竞品调研（12-13~12-19） | P4 | DONE | W-046,W-047,W-086 | CROSS-PROJECT-ANALYSIS；UMA-ARCH-ANALYSIS；PER-PROJECT-REVIEW；projects-research.md | 2026-12-20 |
| T-051 | 诊断 | 取证/历史分支准备（larp-src 切 84fcbca → larp-amd-local → probe-b3-82da929b） | P4 | DONE | W-069,W-071 | albus/larp-src；STATUS §1；HISTORY-INDEX | 2026-12-20 |
| T-052 | 诊断 | 取证探针 v1（84fcbca 护栏+探针）与 12-19 前 5 车（ring chain A/B/C、host State::bind、amdxc64） | P4 | DONE | W-073,W-074,W-075,W-077,W-078,W-080,W-081,W-082,W-084 | CARS 12-19 表；CRASH-STATE-BIND-20261219.md；RING-PROBE-DESIGN-20261219.md | 2026-12-20 |
| T-053 | 诊断 | 取证探针 v2（4 挂点计数/下界；CA140A78）与 19:03 挂起车（0x141 硬重启） | P4 | DONE | W-085 | RING-PROBE-DESIGN-20261219.md；CARS 车6；WATCHDOG-20261219-1918.dmp | 2026-12-20 |
| T-054 | 诊断 | GPU 挂起类（0x887A0006/WATCHDOG 0x141）归因与 DRED 解读（含 P1-1 重发 22:42） | P3 | DONE | W-085,W-097 | CARS P1-1重发；DIAGNOSTICS §2；VERDICTS；WATCHDOG-2242.dmp | 2026-12-20 |
| T-055 | 诊断 | amdxc64 编译崩归因（12-19 14:53 车） | P4 | DONE | W-082 | CARS 车4；DIAGNOSTICS | 2026-12-20 |
| T-056 | 诊断 | BugCheck 0x139 LIST_ENTRY 归因（P1-2 重发死机；显存超预算+refused 2.6TB；KB5077179 口径） | P4 | DONE | W-101 | CARS P1-2重发；122026-17859-01.dmp；memory 12-20 | 2026-12-20 |
| T-057 | 诊断 | Rust 线程栈溢出归因（P1-2b；未命名线程、dump 不可写） | P4 | DONE | W-102 | CARS P1-2b；memory 12-20 | 2026-12-20 |
| T-058 | 诊断 | title ring UAF chain A/B/C 归因与 RVA/释放点证据链（诊断部分） | P3 | DONE | W-040 | VERDICTS；RING-PROBE-DESIGN；CARS；payload1-chains.md | 2026-12-20 |
| T-059 | 诊断 | 驱动实测 5009 与文档统一更正（原记 2010） | P4 | DONE | 12-20 审计 | HARDWARE.md；TUNING-PLAN；4e8bf2b5 | 2026-12-20 |
| T-060 | 诊断 | 上游修复定位：#2593 LARP_COPY_ENHANCED_BARRIER、#6475、#3624 已在新基线 | P4 | DONE | W-063 | CODE-READ-VERDICT-20261216.md；TUNING-PLAN §3 | 2026-12-20 |
| T-061 | 稳定 | 阶段0 生产基线构建与部署：B57E32E4（6213361c+AMD默认+WINDOW_AT）→ Larp-prod | P1 | DONE | W-088 | STATUS §2/§3；TUNING-PLAN §3 | 2026-12-20 |
| T-062 | 稳定 | P1-1 首跑（cache 漏搬+边框，主动中断，非崩） | P1 | DONE | W-095 | CARS P1-1；memory 12-19 22:00 | 2026-12-20 |
| T-063 | 稳定 | P1-1 重发（borderless 修复成功；GPU 挂起 0x887A0006+WATCHDOG 0x141） | P1 | DONE | W-097 | CARS P1-1重发；WATCHDOG-20261219-2242.dmp | 2026-12-20 |
| T-064 | 稳定 | P1-2 首跑（单变量 LARP_COMMITTED_GUARD=1；卡顿主动停止） | P1 | DONE | W-099 | CARS P1-2；memory 12-19 23:24 | 2026-12-20 |
| T-065 | 稳定 | P1-2 重发（同 guard=1，热缓存；00:03 BugCheck 0x139 死机） | P1 | DONE | W-101 | CARS P1-2重发；fps_22888_233154.csv | 2026-12-20 |
| T-066 | 稳定 | P1-2b（+texture_detail=1 level down；显存未超预算但 00:37 栈溢出） | P1 | DONE | W-102 | CARS P1-2b；fps_8936_001429.csv | 2026-12-20 |
| T-067 | 稳定 | P1-2c（原样复跑；01:17:11 世界内≥35min 过门 = B0 基线：guard=1+texture_detail=1） | P1 | DONE | W-103 | CARS P1-2c；fps_23368_004130.csv；STATUS §10 | 2026-12-20 |
| T-068 | 稳定 | P1-3（+LARP_BYTE_VIEWS=0；标题页中断）——按 D-011 取消，不续跑 | P1 | CANCELLED | W-104 | D-011（03:13 自主决策）：取消；user.ps1 已回退 B0；car_gate pre READY（diff=0）；CARS P1-3；logs/archive/20261220-014239-pid22888/ | 2026-12-20 |
| T-069 | 稳定 | 决定 P1-3 去留并执行：回退 LARP_BYTE_VIEWS 回 B0，直接转阶段 2 | P1 | DONE | W-114 | D-011 已执行：user.ps1←user.ps1.bak-P1-2c-gatepass；car_gate pre READY（diff=0）；DECISIONS D-011 | 2026-12-20 |
| T-070 | 稳定 | P1-4 单变量 LARP_SHADER_REPLACE=0 | P2 | CANCELLED | TUNING-PLAN §4 | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 | 2026-12-20 |
| T-071 | 稳定 | P1-5 单变量 LARP_AGILITY=0 | P2 | CANCELLED | TUNING-PLAN §4 | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 | 2026-12-20 |
| T-072 | 稳定 | P1-6 降 GPU 压力单变量（upscaler≥balanced / LARP_RT_WHOLE=1 / GI high→medium 择一） | P2 | CANCELLED | TUNING-PLAN §4 | D-011（on-recurrence）：失败分支诊断项取消；挂起复发另立 T 重开 | 2026-12-20 |
| T-073 | 稳定 | P1-7 VODKA 0.8.1 对照车（可选） | P3 | CANCELLED | TUNING-PLAN §4；D-010 | D-011：可选对照项取消（D-010 翻转条件触发时可重开） | 2026-12-20 |
| T-074 | 稳定 | 过门后单变量试 LARP_OPT_COPY_BATCH 回默认(on)（验证新 main #2593） | P3 | BLOCKED | TUNING-PLAN §4 系统动作 | 需发车（单变量）；等机主开车日 | 2026-12-20 |
| T-075 | 稳定 | 下一车实车验证新门禁逻辑（单变量硬门/fps 门 median≥25/VOID-RING/post pid 路径+日志时效/周期+finally 归档） | P1 | DONE | W-108；审计 §4.2 | 12-20 实车 PID 5588 全流程实跑：pre READY（1 diff）、post PASS（PID 路径=deploy exe、日志 mtime 新于启动、无边框 0x14000000、DISPLAY3、无 SAFE MODE/unknown key）；watch 75min：12:00:09 进世界、12:35:23 过 35min 门、13:14 PASS（292 样本 median 34.9、fps 门 OK、faults/void none、归档 logs/archive/20261220-115909-pid5588）；发现 pre 未检残留 safe-mode.marker → 已补 T-128；退出后已补归档最终日志 | 2026-12-20 |
| T-076 | 稳定 | B0 归因补算：隔离 LARP_COMMITTED_GUARD=1 单独贡献（P1-2c 为 guard+texture_detail 两变量合取） | P3 | BLOCKED | CARS P1-2c；REVIEW §0.7 | 需发车对照（单变量）；等机主开车日（非急） | 2026-12-20 |
| T-077 | 画质 | P2-1 帧率 30→60 cap（LARP_FRAME_RATE=60 / frame_rate=60） | P2 | DONE | TUNING-PLAN §5.1 | 12-20 同车 PID 5588 单变量 LARP_FRAME_RATE=60 vs B0：世界内 105.5min、615 样本 median 34.3 fps（≥30 样本 509/615=82.8%）、watch 292 样本 median 34.9、p10 28.7、max 50.3；判据 median≥30 达标（落 30-35 档）→ 保留 60，基线 B0→B1 加 LARP_FRAME_RATE=60（D-026）；GPU wait≤0.1ms 为 GPU-bound，未达 40-55 目标区间；回滚用 user.ps1.bak-B0-20261220-1158 | 2026-12-20 |
| T-078 | 画质 | P2-2 upscaler_mode=ultra quality → native（base 不掉破 30） | P2 | DONE | TUNING-PLAN §5.2；D-031 | 12-20 13:55 发车 ultra quality 档（PID 17840，exe 087E967E，B1 基线；settings.ini 单变量 quality→ultra quality，备份 settings.ini.bak-B1-20261220-1356）；pre READY、post PASS；日志实证 max_render=2960x1664 max_upscale=3840x2160（原 quality 2560x1440）；前 74.4min watch PASS（292 样本 median 25.3 / min 19.8）；15:25:26 起骤降至 6fps 并持续到结束：5.3-5.9 fps / 165-188 ms/frame、8.4-8.7k draws、GPU 3D 引擎 100% busy、GPU wait 2.3-3.9ms、无故障码/无管线重编译/无设备丢失；D-032 更正：超预算约 0.8-1.2GB 自 14:10（世界分钟 14）即持续 75min 而 fps 正常 22-30，物理 16GB 未用满（自身峰值 13.4GB=82%、PC shared 1.0-1.3GB 平、collapse 后 evict 反而减半）→ 显存超预算为软预算背景非触发；骤降 42→172ms 约 4.1x 且恒约 170ms 与 draws 2.7k-8.7k 无关，根因待判（疑 GPU 时钟/热节流或固定重负载，T-146）。终局：世界内 120min，median 23.6 / mean 20.3 / min 5.4 / max 34.2 / >=30 仅 4.2%。15:56:45 机主令停车（CloseMainWindow 优雅退出；launch.ps1 合并 .err、marker 清除）；判不达标 → 回落 quality（settings.ini upscaler_mode 已改回 quality），B1 基线不变；最终日志归档 logs/archive/20261220-135548-pid17840/play.log.final；不再试 native | 2026-12-20 |
| T-079 | 画质 | P2-3 upscaler_sharpening 0.2–0.4（主观） | P2 | BLOCKED | TUNING-PLAN §5.3 | 需发车+目检；等机主开车日 | 2026-12-20 |
| T-080 | 画质 | P2-4 frame_generation=2x（frame_generator=fsr, fsr_fg_version=3.1；条件 base≥45） | P2 | BLOCKED | TUNING-PLAN §5.5 | 需发车；条件=Phase 2 稳+base≥45；等机主开车日 | 2026-12-20 |
| T-081 | 画质 | P2-5 frame_generator=mvfg 2x–6x（自研，画质目检） | P2 | BLOCKED | TUNING-PLAN §5.5 | 需发车+画质目检；等机主开车日 | 2026-12-20 |
| T-082 | 画质 | 若 JMGO 回 720p 的配置分支（SSAA / 720p+FSR4，先 preflight） | P4 | BLOCKED | TUNING-PLAN §5.6 | 条件触发（JMGO 回 720p）；需发车验证 | 2026-12-20 |
| T-083 | 画质 | 其余 [untested] 画质项评估（不一键 ultra） | P4 | DONE | TUNING-PLAN §5.4 | 评估完成：按 §5.4 决策——GI 保持 high（RX 9000 ultra 有伪影）、其余 [untested] 保持 default、不一键 ultra；具体画质档/锐化/FG 已分别由 T-078/T-079/T-080/T-081（BLOCKED 等车）覆盖；无新增单项收益证据前不排 | 2026-12-20 |
| T-084 | 根治 | 真实释放/回收点与对象头 generation 字段取证 | P3 | DONE | TUNING-PLAN §6；albus/ring-release-recon-20261220.md | 04:35 静态取证完成（子 agent，独立抽查 RVA/vtable 一致）：dtor 0 命中已证——4 派生 vtable 各 7 槽 slot0 是 deleting dtor（0x5ECDB20/0x38F8B90/0x56A6550/0x57F0230），但 derived1 析构被内联在 release_object 0x4F67B10（全镜像 dtor 函数 0 call/jmp）；释放链 collect 0x4F677A0/关停 0x2E7AC60→remove 0x4F678F0→free_slot 0x4F679F0+清 handles[id]→vtable[5]=0x4F67A50→release_object 0x4F67B10（写回 root vt 0x651D140 + 块还池 [0x7ED0458]，块 0x690×300）；gen 无独立对象头字段：obj+0x08=(gen16<<16) OR slot，gen 在 mgr+slot*2，0x5FA040 分配自增；mgr+0x730 handles[300]/+0x1090 ring[300]/+0x1A04 job 游标；两 manager 全局 [0x7ED0450]/[0x7ED0448]；可 hook：0x4F67B10(7B)/0x4F67A50(5B)/0x4F67D00(6B)/0x4F67DB0(5B)/0x5FA040(7B)/0x27ED50(6B)；未定：三型 fault site 均不在 ring 路径、ring 相关性仍上游假设 → T-125 活车验证 | 2026-12-20 |
| T-085 | 根治 | generation check 实现（析构 unregister+gen++；prepare/collect/job 校验） | P3 | TODO | TUNING-PLAN §6；T-084；albus/ring-release-recon-20261220.md | 待 T-125 活车证相关性后实现：gen 为 mgr+slot*2 的 u16（0x5FA040 分配自增；无独立对象头字段），obj+0x08=(gen16<<16) OR slot；guard 需自建 slot→(obj,id) 影子表，在 release_object 0x4F67B10/分配 0x5FA040 挂点，prepare/collect/job 校验 | 2026-12-20 |
| T-086 | 根治 | 槽复用单测 | P3 | TODO | TUNING-PLAN §6 | 待开始 | 2026-12-20 |
| T-087 | 根治 | 2–3 小时 soak 验证（含 ring 不复发判据） | P3 | TODO | TUNING-PLAN §6 | 待开始 | 2026-12-20 |
| T-088 | 移植 | B-001 test-first：LARP_COMMITTED_GUARD=1 已在 P1-2c 过门验证 | P3 | DONE | W-103；B-001 | CARS P1-2c；BACKPORTS B-001 2026-12-20 update | 2026-12-20 |
| T-089 | 移植 | B-001 剩余：补 34 个未守卫 compute shader 的 LARP_COMMITTED_GUARD #ifdef | P3 | TODO | B-001 | 待评估（仅需默认生效/复发时） | 2026-12-20 |
| T-090 | 移植 | B-002 vodka-rdna #349：12 个替换 shader hit-test 顺序 | P3 | DONE | B-002；T-015 | T-015 复核完成：#349 的 12 个 shader 均已在 21 个 guarded shader 内（BACKPORTS B-002 12-20 注），对我方零新增、无需移植；v1.5.0-pre.1 真候选已拆 T-110/113/114/115 | 2026-12-20 |
| T-091 | 移植 | B-003 BedLarp：shader switches + FG async queue | P3 | DONE | B-003；T-015；albus/triage-T091-bedlarp-20261220.md | T-091 评估完成：BedLarp 源码公开 GPL-3.0（HEAD 2b2bba8e，larp-amd 4.6 分叉）；7 项已在基线（amdxc64 cap8+guard make.rs:4003-4015/4905-4914、ADDR_FOLD exact lower.rs:16247、GUARDED=512、NATIVE_F16=1024+探针、FF dedupe draw.rs:4326/4713-4775、mimalloc main.rs:148、BCPack AVX2）；LARP_RDNA_FLOAT 的 MED3 已有 LARP_FAST_MED3=1，余位 MAX_MIN/LEGACY/FRACT 缺 → T-124 env-only P3；HOIST 通用提升缺留档；FG_ASYNC 需真 compute 队列（queues.rs:79 DIRECT）不移植；held presents 先试 LARP_EVEN_PACING=1；同名不同义警告：本树 LARP_ASYNC_COMPUTE=标题补丁、LARP_SHADER_OPT 位序不同（本树 128=HOIST/256=LICM/512=GUARDED/1024=NATIVE_F16） | 2026-12-20 |
| T-092 | 移植 | B-004 VODKA/vodka-rdna small wins（含 Jaxe #345 draw-record pool null-write 20k→40k） | P3 | DONE | B-004；T-015 | 复核完成：Jaxe #345 已由上游 #371（5617766a，08d3ea9956 基线）覆盖、record_room.rs 在树内；XeSS FG/DLSS5 需第三方 DLL/实验 → watch only；FSR 版本开关已有 → 无待移植项 | 2026-12-20 |
| T-093 | 移植 | B-005 tequila：CPU scheduling / pacing | P3 | DONE | B-005；T-015 | T-015 三分诊/复核完成：拆 B-005a subrender 5→8/auto（env-only，T-111 BLOCKED 等车）、B-005b cardmem OOM（T-112 P3/BLOCKED）、B-005c stall lease（T-120 池）、B-005d 低优先观察；已收口 8e02c817b5/9838dda27f/6477d511cf/10574d6e09 | 2026-12-20 |
| T-094 | 移植 | B-006 LMB：visual fixes + build/perf ideas | P3 | DONE | B-006；T-015；T-120 | T-120 复核完成（albus/triage-T120-20261220.md）：循环退出守卫折叠已等价（lower.rs folded_latch+latch_next）；perf_flags 三开关本树无此模块；新候选群组索引 LDS 钳制 → T-122、texture_layout 缓存 → T-123；其余 visual 项无待移植（LMB 模型不同） | 2026-12-20 |
| T-095 | 移植 | B-007 VODKA 0.8.0 other items | P3 | DONE | B-007 | 复核完成：LARP_COPY_ENHANCED_BARRIER 已在基线（#2593）、#6475/#3624 已在基线；F10 frame_rate 选项 15/20/25/30/40/60 但 LARP_FRAME_RATE env 经 Target::Field 接受 1..=1000（larp-hle/src/settings.rs:346-351）→ 120 可 env 用、无需改 UI；PS5 Pro preset/F9 实时 FPS 显示为 UX 非目标项，不做 | 2026-12-20 |
| T-096 | 移植 | B-008 ReVive：copy-queue reorder（已证伪：本树本就不排序）与 PSO cache 思路 | P3 | DONE | B-008；T-015 | T-096 评估完成（albus/triage-T096-revive-20261220.md）：ReVive +8–12% 是 ordered vs unordered 的 A/B（jaxe 排序后被 ReVive d64150f 默认反转关闭）；本树 host.rs copy_send_refs:15722-15819 无 copy→host wait、copy_queue.Wait 仅 geometry_tiles_send:18076 → 本就 unordered，already-in-baseline、无收益可移植；VICBLOB2 LZ4 PSO pack/IoRing 缺失另立 T-121 | 2026-12-20 |
| T-097 | 移植 | B-009 Jaxe：AMD RX 6000+ layer（观察/可借鉴） | P4 | TODO | B-009 | watch；12-20 R-19 快照增量分诊(albus/watch-delta-triage-20261220.md)：37 条→2 候选(T-135 mesh TEXCOORD 裁/T-136 FSR proxy 守卫)+3 评估(T-137 Aetos/T-138 cable 屏障/T-139 junction 存档)+2 已含基线(dc2f985e3a 10 shader 全在 21 个 COMMITTED_GUARD 内；c4e5cbdb7a 本树 07c93bfb hlsl:3483-3500/3919-3983 已跨 Wave32 合并)+30 not-vendoring；官方 GPL-3.0 Radeon 分支；RX7000 原生 FP16 未证实 | 2026-12-20 |
| T-098 | 移植 | B-010 XSEmu / 其它 runner（watch only） | P4 | TODO | B-010 | watch only；12-20 R-19 增量 5f25da8d3b 仅 runners/catalog.json pins→not-vendoring | 2026-12-20 |
| T-099 | 移植 | Backport 优先级重排（review 建议并入 D-006）→ D-014 | P3 | DONE | REVIEW §4；T-015 | D-014：B-008 首 → T-110（VRAM）→ T-111/T-112（CPU）→ T-116/T-117（GPU评估）→ P3；B-004 关闭；B-001 降 P3；B-009/B-010 watch | 2026-12-20 |
| T-100 | 上游 | 上游 rebase：origin/main 08d3ea9956（#454），本地 6213361c 落后 68 提交 | P1 | DONE | W-109 | 已完成（D-012）：rebase 12 提交无冲突（含 #371/#412/#372/#373/#347 等 68 提交、无 ring UAF 修复）；新 HEAD 0cdb4947 已强推 github（保护开启前） | 2026-12-20 |
| T-101 | 上游 | rebase 后重建 exe + 部署 + preflight/门禁 pre（新基线 087E967E 替换 B57E32E4） | P1 | DONE | W-109（依赖 rebase 项） | 重建 1m45s → 35,860,992B sha256 087E967E…246E；--help rc0/无探针；部署 Larp-prod；preflight OK + pre READY；备份 larp-prod-087E967E.exe；发车复验→T-109 | 2026-12-20 |
| T-102 | 上游 | 上游 #2568/#6615/更新核查与邮箱线索持续跟踪（新评论/版本） | P4 | TODO | W-058,W-059,W-067,W-068 | 持续；12-20 快照 larpcity 08d3ea9956（#454）未提 ring；vodka-rdna 88afe4a5f8 XeSS 6x 实验 not-vendoring；tequila v0.5.0 300 条 cursor 卡 7c09631b53 见 T-134/T-140 | 2026-12-20 |
| T-103 | 上游 | 新第三方项目随发现随 --add 入 sources.json（无定时发现） | P4 | TODO | 机主 12-20 指令；TRACKING | 持续；--add 机制就绪 | 2026-12-20 |
| T-104 | 上游 | 上游/三方新快照复核（vodka-rdna v1.5.0-pre.1、Jaxe v2026.12.19.1、larpcity #454） | P3 | DONE | W-110 | 已完成：CHANGED 3 复核；larpcity 08d3ea9956（#371 已随 D-012 纳入）；PROJECTS/BACKPORTS/TRACKING 已更新 | 2026-12-20 |
| T-105 | 上游 | thirdparty digest 历史保留策略（当前每次 changed 重写，靠 git 历史） | P4 | DONE | 12-20 审计 | 决策 D-015：保持「latest delta 重写 + git 历史即归档」，不新增 append 文件（避免仓膨胀）；初次 622 条已另存 albus/thirdparty-digest-prefix-audit 与 triage 报告 | 2026-12-20 |
| T-106 | 仓管 | 权威文档体系搭建（STATUS/CARS/TUNING/RUNBOOK/DIAGNOSTICS/BACKPORTS/DECISIONS/VERDICTS/TRACKING/PROJECTS/GLOSSARY/HARDWARE/HISTORY-INDEX） | P4 | DONE | W-090 | gta6-larp-mainline/docs/ | 2026-12-20 |
| T-107 | 仓管 | 历史报告索引 HISTORY-INDEX 维护 | P4 | DONE | 12-19 | docs/HISTORY-INDEX.md | 2026-12-20 |
| T-108 | 仓管 | 公开仓 README / MAINLINE 状态同步 | P4 | DONE | 12-19~20 | albus/prod-wt/README.md；MAINLINE.md | 2026-12-20 |
| T-109 | 稳定 | rebase 基线 087E967E 实车复验（并入下一车 P2-1 60 cap；新 exe 首启冷编译 ~27min） | P1 | DONE | D-012；T-075/T-077 | 12-20 同车 PID 5588 实跑：087E967E（rebase 08d3ea9956）11:58:55 发车、12:00:09 进世界（热缓存）；世界内 105.5min 至 13:45:40 结束；615 个 sessionwatch 分钟样本 median 34.3 fps / min 26.6 / max 50.3；VRAM 中位 12768/13091 MB；GPU wait 中位 0.0 最大 0.1ms；draws 中位 5729；无故障签名、无 WER/dmp、crashes.log 未更新；退出为外部强杀（D-026），非 exe 回归 | 2026-12-20 |
| T-110 | 移植 | placed texture 随 pager unmap 驱逐（LARP_PLACED_UNMAP_EVICT=0 兜底；VRAM 泄漏） | P3 | BLOCKED | T-015；vodka-rdna 02b78aee97；D-016 | 03:40 评估：补丁 75,890B/8 文件/50 hunks；git apply --check 5 文件直接 patch failed；需 Arc<Placed> 所有权重构/stage 批失效/pager free_map 广播/退役队列，不可盲移植 → 降 P3，按本树模型重新设计后再排 | 2026-12-20 |
| T-111 | 移植 | B-005a subrender workers 5→8/auto（env-only test-first：LARP_SUBRENDER_WORKERS=auto） | P2 | BLOCKED | T-015；tequila 59c45af262 | 需发车（等机主开车日）；subrender.rs 已有实现（默认 BUILT=5） | 2026-12-20 |
| T-112 | 移植 | B-005b cardmem OOM 应急回收 + 单次重试（Adapted from LMB v0.7.0） | P3 | BLOCKED | T-015；tequila b96613af87；D-016 | 03:40 评估：补丁 15,130B/5 文件/+321-17，依赖 card_pool::trim(0) 与 trim_spill_caches；本树无 card_pool 模块（texheap 为 D3D12MA shim，回收原语仅 keep_empty/drain/mips Store::trim 私有）→ 降 P3，需先设计同步 reclaim 映射 | 2026-12-20 |
| T-113 | 移植 | freed view slots 两阶段退役 / presents 队列修正 | P3 | BLOCKED | T-015；vodka-rdna e8b3277ff1；D-016 | 03:40 评估：补丁 26,792B/3 文件（slotfree.rs 354 行重写），依赖 submitahead.rs（本树无该模块）与 ordered submission 打点 → 降 P3，需改到本树 Host::submit 路径（slotfree.rs 现 FRAMES=3/LIMIT 65_536） | 2026-12-20 |
| T-114 | 移植 | trace 不绑未提交列表构建 AS（直接 trace 只见本列表或已提交的 TLAS 版本） | P2 | DOING | T-015；vodka-rdna 55445547bd；D-018 | 03:50 已适配落码 119856cb（rt.rs +211/-3）：Recorded/Earlier/visible_version/earlier_of；structure() 选本列表或已提交版本，无可见版本回落 empty（UNSEEN 计数）；copied/record_jobs 两构造点；报告加 EARLIER_BOUND/UNSEEN；3/3 单测 pass + cargo check rc=0；未入部署 exe 087E967E，实车待后续车；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） | 2026-12-20 |
| T-115 | 移植 | paging wait heartbeat（分页等待 50ms 心跳 + 卡外放显存） | P3 | BLOCKED | T-015；vodka-rdna 5db08082f0；D-018 | 03:50 评估：补丁 24,143B/6 文件；本树 residency.rs 368 行仅 SetResidencyPriority、无 wait_for/heartbeat；descriptor.rs wait_for 是非阻塞排队；无 trim_idle_card_spare/PagingWait/TextureRead；texevents worker 机制相近但需独立设计 → 降 P3/BLOCKED | 2026-12-20 |
| T-116 | 移植 | Aetos 真硬件 Async Compute 队列 | P2 | BLOCKED | T-015；Aetos 2aaaafe952 | 需一车 A/B（等机主开车日）；queues.rs:79 COMPUTE_TYPE=DIRECT、allocators.rs:89 | 2026-12-20 |
| T-117 | 移植 | Aetos 窄化 legacy buffer 屏障 / Fat LTO 构建对比 | P3 | BLOCKED | T-015；Aetos 8a5304dd98；D-018 | 03:50 初评：补丁 44,533B（barriers.rs +350/-44、host.rs +113、shadow.rs +79、Cargo.toml +3-2）；apply 失败（barriers.rs:80 等）；窄屏障需按本树重写；LTO 仅构建参数（默认 lto=thin；可 env 覆盖隔离 target-dir 离线测 size，fps 需一车 A/B）→ 降 P3/BLOCKED | 2026-12-20 |
| T-118 | 移植 | sixseven fence u64::MAX 队列进度校验（主机队列依赖/退役地板不得把 removed fence 当已完成） | P3 | DOING | T-015；sixseven 5b1a1ac471；D-017 | 03:40 已适配并 cargo check -p larp-gpu --release rc=0：host.rs 新增 queue_progress()，替换 7 处裸 GetCompletedValue（copy wait/order/诊断 sent/has_flights/flights/geometry tile unmap/relay fetch；本树无 tiles_fence 对应点）；代码提交 5cd730ca（host.rs +19/-14），未入部署 exe 087E967E；实车复验待后续独立一车；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） | 2026-12-20 |
| T-119 | 移植 | vodka DRED 并发/removal reason、clamp 前 flush、流式纹理 2D read 修复 | P3 | BLOCKED | T-015；166e067792/03bb7da03c/28398694f6/0ed001f0bd/65c272daeb | 03:53 评估：5 补丁均不盲移植——0ed001f0bd 仅 +2 行调用 list.flush_pending_barriers()（本树无该函数，clamp 靠 barriers::Read::widen/Wait::ClampAfter）；65c272daeb 目标 fn read_levels/level_delta（本树 mips.rs 无同名函数，shown_whole 在 complete() 路径）；DRED 三补丁为 host.rs 大改（+137/+208/+39 行，apply 失败；本树 fail 路径 4691 已有 has_dred_report/removal_data，旧 d7baab88/1072b960 已在）→ 降 P3/BLOCKED，DRED 待逐条细核 | 2026-12-20 |
| T-120 | 移植 | 评估池：Aetos 1.9.6 小项、PANDIK VRAM pack、LMB v0.6.3 diff、Allan v58–60、tequila stall lease | P3 | DONE | T-015；albus/triage-T120-20261220.md | T-120 评估完成：LMB 5c6340cd22 → 仅 group_derived/bounds 缺失（T-122）、scan_blocks/LDS reduction evaluate-first；Aetos 1e85539c83 → 多数已有、仅 texture_layout 缓存缺失（T-123）；PANDIK 全默认关/0 符号不移植；tequila stall lease 本树无 phase1/2 卡顿证据（留 evaluate-first）；Allan 超集项 grep 0（留档 evaluate-first） | 2026-12-20 |
| T-121 | 移植 | ReVive 附带项：VICBLOB2 LZ4 PSO 缓存压缩 / IoRing DirectStorage 评估（非 fps 主打） | P4 | DONE | T-096；albus/triage-T096-revive-20261220.md | 实测收口（04:05）：本机 Larp-prod cache/pipelines 两 blob 目录 154,205 文件/175.7MB（A: 79,313 文件 91.2MB，其中 VICBLOB1 79,309 文件 74.6MB≈0.94KB/个、VICMAN 4 文件 16.7MB）；小文件 LZ4 收益有限且需加 lz4 依赖+VICBLOB2 迁移 → 不立项。IoRing：本树已有 dstorage HLE（crates/larp-hle/src/modules/dstorage*.rs、cache/dstorage data.bin 2.7GB）→ 不需要 | 2026-12-20 |
| T-122 | 移植 | LMB v0.6.3 group_derived/bounds：群组索引 LDS 标题上限钳制（本树假设在界内无强制） | P3 | DOING | T-120；LMB 5c6340cd22；albus/design-T122-lmb-group-bounds-20261220.md | 04:22 已落码 52ac8a2c（lower.rs +162/-9）：group_derived（groupId→phi/ALU 闭包，不穿 EXEC 掩码）+ bounds=(标题 LDS dwords, derived)；ds() 对地址寄存器派生自 groupId 的访问逐 dword IULT 夹取，越界读/原子返回 0、写/原子 guard 掉；sub-dword/b32-b128/atomic 路径同 LMB；2 个 group_derived 单测 pass；lib 全套 487 pass/2 fail（两 fail 基线同样复现=既有 GPU warp 问题）；未入部署 exe 087E967E，实车验证待后续车；Cache: FULL（lower.rs 在 sources()→shader cache 全重建）；12-20 R-27 随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） | 2026-12-20 |
| T-123 | 移植 | Aetos 1.9.6 resource::texture_layout 分片缓存（纯 perf，本树无缓存） | P3 | BLOCKED | T-120；Aetos 1e85539c83；albus/triage-T120-20261220.md | 04:2x 评估：Aetos resource.rs +140/-7 把 texture_layout 改为返回 Arc<Texture> + 归一 mips(mip_count)+1024 分片缓存；本树返回 owned Texture、7 处调用点需改（copyback/buffers.rs:360、resource.rs:202/3762/3858、texevents.rs:2404/4711）；纯 perf 无热路径实测证据 → 暂不立项/降 P3 BLOCKED | 2026-12-20 |
| T-124 | 移植 | BedLarp LARP_RDNA_FLOAT 余位（MAX_MIN/LEGACY/FRACT）env-only 一车（不设默认） | P3 | BLOCKED | T-091；albus/triage-T091-bedlarp-20261220.md | 需发车：~275 行；MED3 已有 LARP_FAST_MED3=1；其余位仅 env 试验、绝不设默认（Aetos 实验 shader hang 前例）；等机主开车日 | 2026-12-20 |
| T-125 | 根治 | ring 释放路径探针活车验证（改挂 0x4F67B10/0x4F67DB0/0x5FA040/0x27ED50 只计数+环形缓冲；证 ring 相关性） | P3 | BLOCKED | T-084；albus/ring-release-recon-20261220.md | 需发车（取证版 exe，非生产）：不得再挂 vtable slot0（结构性 0 命中）；Fault-site 不在 ring 路径，先证相关性再写 generation guard；等机主开车日 | 2026-12-20 |
| T-126 | 上游 | 第三方启动器/修改器候选池评估：Darner、CNF Larp、LarpCity 正式版/测试版、VODKA、jaxe、Kerosene 修改器 | P3 | DONE | 机主 12-20 12:13 提供清单 | 机主外部资料摘录（未核实）：Darner=N卡旗舰功能最全；CNF Larp=最稳老牌（options.ini resolution 保持 default）；LarpCity 正式版=社区口碑；LarpCity 测试版=139 改动/首启重译约22min；VODKA=性能向+13%+MFG Unlocker；jaxe=A卡优化；Kerosene=修改器（非移植层，F4/F6 菜单）。待逐项核实来源/许可/分支归属并评估可借鉴项；只作候选参考，未核实前不立项。12-20 机主补充 VIctory-Bogdy 与 portwatch-vi.xyz 排行榜：已核实官方站=git.victorybogdy.com/victory-bogdy/victory-bogdy（旧 git.gtahub.st/ByBogdy/victory-bogdy 仅作历史+Launcher1.8.0，旧 GitHub 址不可用）；GPL-3.0；当前最新 engine V3.0.0 + Launcher 2.2.0（12-20 更新；GTAHub 旧 V2.5.0）；AMD 实测向、NVIDIA experimental、Intel 未验；需 x86-64-v3 CPU（AVX2/BMI2/FMA）；首次准备可>1h；V3.0.0 官方称单 PC 对比 V2.7.0 +14% avg FPS、1% low +5%、VRAM 13.4GB(原12.9)；pcportdb 社区榜第1/15（93% score、133 testers、AMD 30.1 vs NVIDIA 26.2 fps、playable 97%、0.58 crash/h、VRAM 11.9GB/RAM 12GB）；详见 T-130/D-027；12-20 14:10 机主再提供 vodka-rdna 中文工具箱与迈阿密6中文启动器‘也说是A卡最强’→ 核实为 3DM/网盘整合包（非官方），官方内核候选=vodka-rdna v1.4.2 等，见 T-131/T-132/D-028。12-20 R-19 已全部核实（albus/candidate-pool-verify-20261220.md）：0 新立项 0 入池。Darner=GTA HUB TrustNo1/Darner v2026.12.18.02 GPL-3.0 VIctory 系，main 由 larp 1c2a608 机械改名；F1 面板/训练器约100项/手柄+背键/宏属实（未发现脚踏板）、TrustNo1 是维护者非分支；本树已有 mods 加载器+LARP_TRAINER=1。CNF Larp 非独立分支：CNF 原件 1c2a608 存 larpcity stock-original（上游祖先）；SeriesX/键鼠/11语言属 LarpCity，resolution=default 仅旧构建需（README:76 v4+ 已修）；市面带 CNF 名的启动器是第三方。LarpCity 正式版=上游本身（gamingwithhomie 维护；内置 XeSS 不实：docs/frame-generation.md:3 明写不随包发）。测试版=v1.4-rc.2 139 PR/RR/native16/Streamline/约370MB/约22min 属实且本树基线 08d3ea9956 已含（RR settings.rs:485-488；native16 docs/environment-variables.md:244,261；Streamline frame-generation.md:7）。jaxe=GPL-3.0 分支主要 Radeon，RX6000+调优/小显存 Auto/车灯修复/启动器回滚属实，RX7000 原生FP16 未证实，官方仅 AMD。Kerosene=ACDevkit/Kerosene MIT ViceHook 训练器非移植层（F4/F6 热键属实；改枪/物品1627/传送1414/Spooner/中文），不入池。勘误注记已写 PROJECTS.md | 2026-12-20 |
| T-127 | 基建 | 上下文预算治理（每轮 context_guard 门 + 输出限流/子代理 + 检查点 + 项目记忆目录对齐） | P2 | DONE | 机主 12-20 12:29 令；D-025 | 12-20 已落：albus/context_guard.py 读最新 transcript context-usage 实测 255k/512k（50%）、4 次硬压缩、17.3MB/3855 行；根因=压缩后 77k→255k 主要由 conversation（228k）即每轮大工具输出直灌；宿主无按轮上下文门，仅近 512k 硬压，经济模式 enableModelOptimization=false；AGENTS 铁律14 + MEMORY 条目；albus/CONTEXT-CHECKPOINT.md；prod-wt/.workbuddy→父 .workbuddy junction（记忆目录对齐） | 2026-12-20 |
| T-128 | 基建 | car_gate pre 增查残留 cache/safe-mode.marker（强杀/崩溃后下次启动会请求一次性 Safe Mode；须 LARP_SAFE_MODE=0 显式拒绝或先清 marker） | P2 | DONE | 12-20 车 PID 5588 退出分析；CARS P2-1；D-026 | 发现：P1-2c 与本车均为外部强杀，遗留 cache/safe-mode.marker；本车启动日志 WARN=自动 Safe Mode 请求被 LARP_SAFE_MODE=0 拒绝（否则下一车静默进 Safe Mode 烧一车）。已改 car_gate.py pre：marker 在场打印 INFO + 检查 LARP_SAFE_MODE=0 是否拒绝，否则 FAIL；自测 marker 在场→OK(refused)（pre 仍 READY），marker 已移至 albus/evidence-safe-mode-marker-pid5588-20261220.txt 并复跑 pre | 2026-12-20 |
| T-129 | 基建 | cache 后台写队列满丢弃 shader cache entry（本车 1 条 25482B，下次启动重译该条） | P4 | TODO | 12-20 车 PID 5588 日志 WARN larp_pipeline::cache | 本车日志 1 条 WARN：an entry of 25482 bytes was not saved (background writer behind, queue full); 1 dropped so far (expected 0)；未扩大、不影响本车；P4 观察复发，若多车累计再查 background writer 队列容量；12-20 R-19 源码核实：cache.rs:41 WRITER_QUEUE_CAP=1024 + PENDING_BYTES 独立上限，:353 try_send 非阻塞、满时 :358 记 dropped WARN（注释 Sized for cold bursts）属设计内安全丢弃，下次启动重译该条；仅 1 条 25482B，暂不调参，维持 P4 观察复发 | 2026-12-20 |
| T-130 | 上游 | VIctory-Bogdy V3.0.0 受控 A/B 对照（独立目录、同机同设置 vs 087E967E/B1） | P3 | BLOCKED | T-126；机主 12-20 14:02 提供；D-027 | 核实结论：‘A卡最强’来自社区聚合榜（pcportdb 第1/15：93% score、133 测试、AMD 30.1 fps；portwatch 亦列头部），分数混进度/稳定/画质/帧率且多为 RT on 默认报告，不是同设置受控基准；其 AMD 30.1 与本机 087E967E B1 实测 median 34.3（4K/FSR quality/60cap）口径不同，不能直接判胜负。候选动作：独立目录装 V3.0.0 做一车同场景同设置 A/B（非本项目 exe、不触发本项目缓存；首备可>1h、VRAM~13.4GB），或抽读 GPL-3.0 源码找 AMD 优化点；需机主同意且非游玩窗口，不替换生产 | 2026-12-20 |
| T-131 | 上游 | AMD 分支/整合启动器受控 A/B 候选：vodka-rdna v1.4.2（官方 GPL-3.0）+ VODKA 0.8.1 / LarpCity 1.4-rc.2 / LMB 0.7.0 | P3 | BLOCKED | T-126；机主 12-20 14:10 提供；D-028 | 核实：vodka-rdna 官方=github.com/VGLALALA/vodka-rdna（AMD fork of VODKA；shader 不在仓库，launcher 从 VODKA v0.5.5 release 按 SHA-256 拉取）；最新 v1.4.2（12-19；shader translator+12 replacement shaders 变更→需 Prepare Shaders 一次性重建；官方单卡 RX 7900 XTX 4K/FSR Quality/60cap 同场景 2min：avg 53.8（pre.4 50.8）、5s最低 50.2、峰值显存 10.66GB vs 10.94）→ 与本机场景/口径不同不可直接比；官方警告 AMD 实验性；v1.4.2 含 record pool 40k（本机 087E967E 已有）与 ray-query hit 守卫 12 shader（T-090 已核 12/12 已含）；画面修复 LMB 0.6.3 等可作为后续源码评估候选。候选动作：独立目录做受控 A/B（需机主同意+非游玩窗口，不替换生产），先官方 release+SHA256，不用整合包 | 2026-12-20 |
| T-132 | 上游 | 第三方中文整合启动器/工具箱核实（vodka-rdna中文工具箱、迈阿密6中文启动器、豆姐SuperGTA、小鹭工具箱） | P3 | DONE | 机主 12-20 14:10 提供；D-028 | 核实（3DM/网盘第三方分发，非各引擎官方）：① ‘vodka-rdna 中文启动器工具箱 12.18 1.4.2-pre.2’ 是整合包（含运行库+一键启动），基于旧 pre-release；官方现已 v1.4.2 正式版（12-19）+ 试版 1.5.0-pre.1，官方只分发 vodka-rdna-win64.zip+SHA256SUMS.txt；② ‘迈阿密6 中文启动器’=3DM wdh1441 帖（12-19 更新；Quark 网盘），打包 LarpCity 1.4-rc.2+VODKA 0.8.1+Victory Bogdy 2.6+LMB 0.7.0-hotfix2 并改 F10 汉化/热键，加 DLSS5/‘解锁终极版’/6 倍帧生成（均非引擎官方功能，解锁/超倍 FG 属外挂式 mod+法律/ToS 风险）；③ 豆姐 SuperGTA=多内核管理器（github Linehart1995/DoujieHub）；④ 小鹭工具箱=内置 8 核心+运行库+在线更新的整合箱。判定：‘A卡最强’说法指向它们打包的内核而非启动器本身；整合包二进制不可溯源、可能改 DLL/带解锁/网盘来源，不进入生产；只允许官方 core + SHA256；如要试按 T-131 独立目录受控 A/B | 2026-12-20 |
| T-133 | 基建 | sync_to_repo 与 GitHub 自动 watch 写回冲突（docs/upstream-status 旧副本会覆盖 mainline 新快照） | P2 | DONE | 12-20 14:16 R-17；D-029 | 触发：watch workflow push c96af32c 更新 mainline/upstream-status.{md,json} 后运行 sync_to_repo 显示 DIFF 2（docs 3569B 旧 vs repo 3943B 新），若 --apply 会回退新快照。修复：sync_to_repo.py MAPPING 移除 upstream-status.{md,json}（归 repo/动作所有，注释 D-029）；docs 副本回写最新（3943/8309B）；sync dry-run 0 file(s) differ；T-031 手触 dispatch 也已完成（见 T-031 记录） | 2026-12-20 |
| T-134 | 基建 | thirdparty_watch.py compare≥250 拒绝推进 cursor，tequila v0.5.0 增量 300 条被永久卡住（每日 watch 报错、digest 无 tequila 段） | P2 | DONE | albus/watch-delta-triage-20261220.md §3；D-030 | 12-20 R-19 分诊发现：watch 快照 tequila v0.4.3→v0.5.0 为 300 commits，thirdparty_watch.py:124-126 commits>=250 返回 None refusing to advance head → state 仍 7c09631b53、digest 无 tequila 段。R-21 修复：新增 list_branch_commits 分页（compare total_commits>len 时按分支分页至 total 或 merge_base/prev_head 边界；compare 失败且有 prev_head 时以 prev_head 为边界，不再退回 3 天窗口）；commit_files 加 3 次重试+40s 超时、workers 6→4。验证：py_compile OK；helper 实测 tequila 300 条 67.7s；push 18b43a66 后手触 workflow_dispatch run 50596693262 success → digest 出 recompdev/tequila 284 new code commits (compare-paged)、state head 7c09631b53→5ec53af67f（push e47af7cc），本地已 ff；T-140 分诊启动 | 2026-12-20 |
| T-135 | 移植 | Jaxe ee1edaa410：6 组超大 mesh 输出按 OSG1/ISG1 白名单裁未用 TEXCOORD（larp-shader emit/lower.rs+mod.rs ~110 行） | P3 | DOING | albus/watch-delta-triage-20261220.md §2.1；D-030 | port-candidate 证据最强：本树 lower.rs:12048-12059 仍为同一 shortcut（超 32KiB 仍按线程上限发出、无白名单）；实测本机 created-shaders.bin 6 对 MS/PS hash 全在、OSG1/ISG1 BLAKE3 前 8B id 与 Jaxe 白名单 12/12 一致；Cache FULL（lower.rs/mod.rs 在 sources()，需 blake3 依赖）；部署前按 D-024 先问机主，先离线适配+单测，实车一车验；12-20 R-26 已落码 489d4ca9（GPL-3.0 署名；上游提交 GitHub API 核对 +127/-8 与补丁一致）：lower.rs+mod.rs+host.rs（CreatePipelineState map_err explained）+36 处测试 Parts 字面量补 &[]；unused_mesh_texcoords 白名单 12 ISG1+6 OSG1 id 与上游逐值一致；pixel s.inputs 与 mesh !fits 后 self.s.outputs 同裁；packed_half/input_packs/free 改用原签名 x.inputs/x.outputs；新增 omit_texcoords_tests 与 tests/mesh_outputs.rs（#[ignore]，需 LARP_TEST_SHADER_CACHE+validator+mesh GPU）；验证 cargo check --release rc0（含 --features host 与 mesh_outputs 编译通过 1 ignored）；omit_texcoords_tests 1/1；lib 490 passed/2 failed 均为 WARP 预存（基线同值，compute 路径）；Cache FULL 待部署（按 D-024 先问机主）；12-20 R-27 真缓存+D3D12 集成测试实测通过（6/6 对 translate+validator.validate+host.mesh_pipeline，197MB created-shaders.bin+LARP_DXIL，6.15s）；随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） | 2026-12-20 |
| T-136 | 移植 | Jaxe 9ebc3c8c97：FSR proxy Context::make 前后查 GetDeviceRemovedReason 拒绝已移除设备建上下文（fsrfg.rs ~+30 行） | P4 | TODO | albus/watch-delta-triage-20261220.md §2.2 | 本树 fsrfg.rs:341-393 无此检查（仅 opt-in LARP_FSR_PROXY 路径 fsrfg.rs:543-547/691 调用）；Cache NONE 低风险，可先离线落码 cargo check+单测，实车仅 opt-in proxy 车顺带覆盖 | 2026-12-20 |
| T-137 | 移植 | Aetos afc0881be6 early copy uploads（host.rs 提前 small_and_heap_send+signal_copies）evaluate-first | P3 | TODO | albus/watch-delta-triage-20261220.md §1.2/§4 | 本树 host.rs:19027/19224-19241/15346 结构似但 small_and_heap_send(number,queue,&mut pre) 签名/前置依赖不同，不能照贴；需按本树重写+env 开关+一车 fps A/B；未证收益前不默认；Aetos 1.9.8 fdcd52ba40(VramGuard/XMA lead) 本树无对应机制→not-vendoring | 2026-12-20 |
| T-138 | 移植 | Jaxe e758b81ca2 cable mesh 对 opt-in 全局屏障（38ad582f523fd7cf+d42a2d8a9d2c954a） | P3 | TODO | albus/watch-delta-triage-20261220.md §2.3 | evaluate-first 条件触发：两 hash 实测在本机 created-shaders.bin #10138/#10139；无 DRED 证据指向该对且 Jaxe 自标实验/可能降 fps → 仅挂起复发且 DRED/日志指到再按 HostList noted_barrier+record_global_on 做 env 一车，不进默认 | 2026-12-20 |
| T-139 | 移植 | Jaxe 147c9b282b：存档版本扫描支持 junction 链接版（xgamesave.rs） | P4 | TODO | albus/watch-delta-triage-20261220.md §1.3 | evaluate-first：本树 xgamesave.rs:324 file_type()?.is_dir() 同样跳过 junction、:367-368 清旧版；仅当同步工具链接存档目录的需求出现再做 | 2026-12-20 |
| T-140 | 上游 | tequila v0.5.0 新 300 条 commit 分诊（与 T-015 旧 256 条 SHA 交集 0，疑 main 重写/重基） | P3 | DONE | albus/watch-delta-triage-20261220.md §3 | 12-20 15:57 分诊完成（albus/triage-tequila050-20261220.md，112 行）：284 code=130 merge+154 非merge；按区 gpu131/shader126/core11/hle10/other6；非 merge 判定：port-candidate 2（b6c9fca526 LMB unseen_when_empty→T-141；115680e65b fence null-event→T-142）、evaluate-first 4（7f487ad4cd+5a59892731 scan_blocks→T-143；f519449e5c physical_chunks→T-144；5459167605 BCPack/audio→T-145）、already-in-baseline 2（9074d56398 INSERTQ thunk+LARP_WAIT_SPIN_US；a4529ecb06 stream_band saturating_sub）、not-vendoring 146（UI/F9/F10 13、tequila 自有 shaders/replace 56、私有子系统 77）；无 0x887A0006/0x141/ring/amdxc64 新修复；与 T-015 旧 256 条交集 0 | 2026-12-20 |
| T-141 | 移植 | LMB v0.7.0 b6c9fca526：unseen_when_empty（ray-query made.rs 空表判定） | P3 | TODO | albus/triage-tequila050-20261220.md；D-031 | port-candidate：本树 made.rs:484-538 与补丁前上下文逐行一致（implies :372、!some_lane :522）；made.rs 在 sources() lib.rs:101 → Cache FULL；rayquery.rs 半不适用（本树无 committed_corners/synthetic_triangle）；需一车，部署前按 D-024 先问机主 | 2026-12-20 |
| T-142 | 移植 | tequila 115680e65b：null-event CPU fence wait 不再 settle 全部在飞 flights（fence.rs/host.rs/queue.rs） | P3 | DOING | albus/triage-tequila050-20261220.md；D-031 | 12-20 16:30 已落码 commit 7b1999f5（adapted tequila 115680e65b, GPL-3.0）：fence.rs 加 Fence.asked（队列 Signal 最高值）、signal_coming=asked>=value、spin_until(20µs)、wait_null_event_with 仅 !signal_coming 时 settle、2ms 分片重查、rewind 在 publish_locked 检测 value<current 时 asked.fetch_min；framewaits::signalled 无条件记录 asked（queue.rs:1086 已调用无需改），host.rs 不改；新增 fence 4 单测+framewaits 1 单测（含 RED 突变验证）。验证：cargo check -p larp-gpu --release rc=0；fence::tests 12/12、framewaits 2/2、late_signal_tests 1/1 通过。Cache NONE；状态 DOING 待重建部署（与 T-114/T-118/T-122 一起，部署前按 D-024 先问机主）后实车验证；12-20 R-27 机主授权重建决策后随批重建部署 exe 80FBCE8F 到 Larp-prod（car_gate pre READY；基线 B2），实车待开；12-20 17:03 发车实车验证中 PID 25244（post PASS；watch 75min+fps_monitor 180min 后台） | 2026-12-20 |
| T-143 | 移植 | LMB v0.7.0 scan_blocks/LDS-reduction（7f487ad4cd+5a59892731，T-122 二阶段） | P3 | TODO | albus/triage-tequila050-20261220.md；D-031 | evaluate-first：本树 grep lds_scan_enabled OR FAST_SCAN_BARRIER_HASHES 0；实测本机 created-shaders.bin 7/7 hash 在（b1317a69b11072be 等 3 个走本树翻译器未替换）；Cache FULL；先确认视觉/性能复现再做 | 2026-12-20 |
| T-144 | 移植 | tequila f519449e5c：physical_chunks 回调/栈 32 缓冲（hooks.rs 部分） | P4 | TODO | albus/triage-tequila050-20261220.md；D-031 | evaluate-first：本树 hooks.rs:1771-1782 physical_chunks 与补丁前一致；dstorage starved 唤醒同构；GlobalTableGate/audio pacer 不适用；Cache NONE | 2026-12-20 |
| T-145 | 移植 | tequila 5459167605：BCPack AVX2/BC7 + 音频并行（新模块 crates/larp-opus） | P4 | TODO | albus/triage-tequila050-20261220.md；D-031 | evaluate-first：约 7.1k 行新子模块，本树无；仅当纹理/音频加载实测为瓶颈再评估；Cache NONE | 2026-12-20 |
| T-146 | 诊断 | 15:25 帧率骤降根因判别（GPU 时钟/温度/功耗遥测 + 暂停菜单/同区 quality A/B） | P2 | DOING | D-032；albus/_tmp_analyze_collapse.py | 车2 骤降证据：15:25:21 23.8fps/42ms/5745draws → 15:25:26 16.7/59.9 → 15:25:31 起 5.8fps/172ms/2728draws 并持续到结束 31min；此后帧时 163-188ms 恒定与 draws 2.7k-8.7k 无关；GPU busy 99-100%、prep 4-5ms、GPU wait 0.5→2-3.5ms、无故障/无管线重编译/无驱动事件；显存自身 13.3-13.4GB（16GB 的 82%）不随 collapse 跳变、shared 1.0-1.3GB 平、evict 由 ~800 次/30s 降到 ~205/30s（非 thrash）；超预算自 14:10 已 75min fps 正常 → 排除显存触发。候选：A GPU 时钟/电源/热节流（~4x 恒定 slowdown）；B 场景/特效/超分固定重负载。Windows 内置计数器无 GPU 时钟/温度（只有 GPU Engine/Adapter Memory），需下个开车日：①用 HWiNFO/Adrenalin/GPU-Z CSV 记录 GPU clock/temp/power 与 fps 同步；②复现时按暂停/菜单看帧时是否仍 ~170ms；③同区/类似场景 B1 quality 复测；④记录重启/冷却后的表现。判别前不归因硬件。16:10 工具落实：机主指 E:\新建文件夹\本地磁盘 找到 GPU-Z 2.68.0（Downloads\GPU-Z.2.68.0.exe，11,405,088B，sha256 147d70853cc2f4bc…，TechPowerUp 签名有效），已复制到 albus/tools/GPU-Z.exe；GPU-Z 支持命令行 -log <csv> 记录传感器（核心/显存时钟、温度/热点、显存温度、功耗、风扇、负载）；HWiNFO64/Afterburner/LibreHardwareMonitor 均无；AIDA64 Extreme 6.00（tools\aida64extreme600）过旧不用于 RDNA4。下次开车：GPU-Z.exe -log albus/gpu_watch_<pid>.csv 与 fps_monitor 对齐，骤降前后对比时钟/温度/功耗；12-20 17:03 发车 PID 25244（exe 80FBCE8F B2+R-27 批 T-114/T-118/T-122/T-142/T-135；B1 env 60cap；新 exe 首启冷编译）：GPU-Z `-minimized -log albus/gpu_watch_20261220_1705.csv` 实测在录（17:02:54 起含 GPU Clock/Mem Clock/Temp/HotSpot/Mem Temp/Fan/Load/Mem Used/Power/Voltage/CPU）；fps_monitor 180min 后台；骤降再现时按暂停菜单看帧时是否仍 ~170ms 并记时刻，车后回放 CSV 对照 | 2026-12-20 |
<!-- LEDGER:END -->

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
2. **画质档（GPU 富余，wait 0.0 ms）**：现状 4K 输出 + FSR4 quality（渲染 2560x1440）。逐档试 `upscaler_mode=ultra quality`（≈2960x1664）→ `native`（3840x2160），条件：base 不掉破 30。回落 quality。**12-20 实测（T-078/D-031）：ultra quality 判 FAIL（120min median 23.6、≥30 4.2%，末期 15:25 起骤降 ~6fps；显存超预算为长时软预算背景非触发（D-032）；已回落 quality）；不再试 ultra/native。**
3. **FSR 版本/锐化**：默认已是最新 FSR 4.1.2（日志 `runs="4.1.2"`），一般不动；可试 `upscaler_sharpening=0.2–0.4`（主观）。
4. **GI / [untested]**：GI 保持 high（RX 9000 ultra 有伪影）；其余 [untested] 保持 default（别一键 ultra）。
5. **帧生成（最后，孤立变量）**：条件 = 阶段 1 稳 + base ≥45。`frame_generation = 2x`（`frame_generator = fsr`，`fsr_fg_version = 3.1` 已钉）→ 35 分钟门 + 无 `0x887A0006`；不稳立刻回 off。风险依据：AMD 官方建议 base ≥60 才开 FG（<30 避免）；VODKA #4311/#3993 上 9070 系 FSR FG 2x 仍报 device removed；1.3.0 时代 9070 XT 上 FG 3.1/4.0.2 3–5 分钟崩。再进一步才试 `frame_generator = mvfg`（2x–4x，自研、任意卡；画质需目检）。**不碰 OptiScaler。**
6. **若 JMGO 回到 720p 模式**：`resolution=1280x720` + `WINDOW_AT` 对齐；画质可用 1664x936 / 1920x1080 输出由 DWM 下采样到 720p（SSAA）或 720p+FSR4；先跑 preflight。

## 6. 阶段 3 — ring UAF（0xC0000005）才是"彻底不崩"的正事

- 配置改变不了它；它每车随机 40 分钟–3.6 小时（今天 3/6 车）。能做的：勤存档、崩后重启、收集 RVA。
- 现有取证结论（2026-12-20 04:36 静态取证，`albus/ring-release-recon-20261220.md`，RVA/vtable 已独立抽查）：四站点高频（insert/remove 已达 1,048,576 限频下界，prepare/collect 32,768）；**4 个 dtor 挂点命中 0 已解释**——4 派生 vtable 各 7 槽，slot0 虽为 deleting dtor（`+0x5ECDB20`/`+0x38F8B90`/`+0x56A6550`/`+0x57F0230`，root `+0x2C849D0`），但 derived1 析构被内联在 `release_object +0x4F67B10`，全镜像对 5 个 dtor 函数 0 个 call/jmp、census 只见 `0x638D530` ⇒ **挂 slot0 结构性永不命中**。
- **真实释放/回收链（已证）**：collect `+0x4F677A0`（或关停 `+0x2E7AC60`）→ remove `+0x4F678F0` → free_slot `+0x4F679F0` + 清 `handles[id]` → `vtable[5]`=`+0x4F67A50` → **release_object `+0x4F67B10`**（内联析构，写回 root vtable `+0x651D140` 不清 0；块还池 `[0x7ED0458]`，块 0x690×300）。构造：`+0x4F67D00` → `+0x4F67DB0`（写 vt→`0x638D530`）；creator `+0xD0610` 调构造后 insert `+0x53346F0`，insert 返回 -1 时调 `+0x4F67B10` 回滚。
- **generation 字段**：无独立对象头 generation 字段；`obj+0x08=(gen16<<16) OR slot`，gen 在 `mgr+slot*2`（`+0x5FA040` 分配时自增）；mgr `+0x000` gen[300] / `+0x258` 空闲 id 栈 / `+0x708` 计数 / `+0x730` handles[300] / `+0x1090` ring[300] / `+0x1A04` job 游标；两个 manager 全局：`[0x7ED0450]`（prepare/collect/job/creator）与 `[0x7ED0448]`（insert 调用）。prepare/collect/job/remove 均不校验 gen。
- **可 hook（5B detour 可行，纯 push/sub 序言无 rel/rip）**：`+0x4F67B10`(7B)、`+0x4F67A50`(5B)、`+0x4F67D00`(6B)、`+0x4F67DB0`(5B)、`+0x5FA040`(7B)、`+0x27ED50`(6B)；job_thunk `+0x5153C90` +5 处含 RIP 载入不可直 detour。
- **未定**：三型 fault site 均不在 ring 路径、附近无 ring 常量——**ring 相关性仍是上游假设** → T-125 活车只计数探针先证相关性。
- **路线**：T-125（挂 `+0x4F67B10`/`+0x4F67DB0`/`+0x5FA040`/`+0x27ED50` 只计数 + 崩溃前环形缓冲 obj/id/vtable；不再挂 slot0）→ 有相关性证据后写 generation check（自建 slot→(obj,id) 影子表；release/分配挂点；prepare/collect/job 校验）→ 槽复用单测 → 2–3 小时 soak。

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