# 全轮次对话/工作覆盖审计 — 五条任务机制（2026-12-20）

> 审计对象：机主 2026-12-20 02:58:09 指令（S7-031）提出的 5 条要求 × 本项目 2026-12-07 19:42 → 2026-12-20 02:58 的全部对话轮次与工作。
> 证据级别：本报告数据均为**实测**（会话 JSONL 解析、流水 grep、GitHub/Gitea API、`plan_status.py` 校验输出）。
> 原始材料：`albus/audit-all-rounds-user-messages-20261220.md`（195 条人类消息）、`albus/audit-all-rounds-work-inventory-20261220.md`（W-115）、`albus/plan_ledger_draft_rows.md`（总账行）、`docs/TUNING-PLAN.md` §0（唯一依据）。

## 0. 结论先行

**机制建立前：5 条要求 0 条完全满足，2 条只有局部痕迹（1、2），3 条完全空白（3、4、5）。**
- 权威调优方案 `TUNING-PLAN.md` 在 12-19 19:55 才出现（12-07→12-19 白天的工作**全部早于方案**，天然账外）；即使方案出现后新增的门禁/音频/thirdparty/仓库治理也**没有**入方案。
- 全轮次工作盘点 **W=115** 项（12-07→12-20），按"主题词是否在 TUNING-PLAN 命中"的口径：**账内 30 项（26.1%）/ 账外 85 项（73.9%）**。
- 全轮次人类消息 **195 条（会话内去重 188；含范围外相邻会话 S8 共 209/202）**，7 个主会话目录 + 1 个相邻会话；其中 11 条诉求/决策在 11 份 docs 里 0 命中（疑似账外），本轮逐条处置。
- 以前**从没有**整体事项总数、完成百分比、每轮统计、统一任务编号或"必须全含"的优先级队列；TUNING-PLAN 用自己的"车 1–7 / 步 1–6"序号，与 CARS 的 `P1-x`/`P2-y`、BACKPORTS 的 `B-xxx`、DECISIONS 的 `D-xxx`、VERDICTS 的 `V-xxx` 互不引用。

**本轮建立后：5/5 可校验满足**（`docs/TUNING-PLAN.md` §0 总账 T-001…T-108 + `mainline/scripts/plan_status.py` fail-closed）。本轮进度：**DONE 65 / 有效 108 = 60.2%**（加权 60.2%；CANCELLED 0；未完成 43：NEXT 2 / BLOCKED 4 / TODO 37），已写入 §0.3/§0.4（`R-20261220-01`）。

## 1. 审计范围与方法

| 项 | 实测值 |
|---|---|
| 会话文件 | 7 个主目录（S1 `2f7372b7` 148 条、S2 `e50bfca6` 3、S3 `b5974f17` 6、S4 `077d53a0` 2、S5 `6c627396` 3、S6 `7f7e23f4` 2、S7 `eb12b80d` 31）+ 相邻附录 S8 `4e290d86` 14 条（spaces 工作区 12-19 20:36–21:41） |
| 用户消息 | 7 目录原始 **195** → 会话内去重 **188**（全局文本去重 147 种）；含 S8 **209/202**；时间 2026-12-07 19:42:16 → 2026-12-20 02:58:09 |
| 消息分类（7 目录） | A 常驻规则/偏好 19 · B 任务/请求 100 · C 纠正/批评 19 · D 决策/裁决 45 · E 其它 12 |
| 工作盘点 | W-001…W-115（12-07 14、12-08 15、12-09 7、12-11 5、12-12 3、12-13 3、12-14 2、12-15 9、12-16 5、12-17 3、12-18 1、12-19 34、12-20 14；12-10 无日志属记录缺口）；结局 DONE 82 / FAIL 17 / PENDING 10 / INTERRUPTED 5 / UNKNOWN 1 |
| 方法 | ① 两个独立子 agent：会话 JSONL 只读取用户消息并分类 + 流水/报告/docs 盘点 W；② 关键词法判定旧方案账内/账外（小写子串，命中词与零命中文档均存证于子报告）；③ 本轮新建 T 编号总账，逐 W 映射并用脚本校验 115/115 全覆盖；④ 脚本校验队列/记录/状态/进度。 |

## 2. 五条要求逐项核对（之前 vs 本轮建立后）

| # | 要求（机主原文要点） | 建立前（12-07→12-20 02:58） | 前判定 | 本轮建立后（实测） | 后判定 |
|---|---|---|---|---|---|
| R1 | 发现的事项全部编号并记录到权威调优方案 | TUNING-PLAN **无任何编号/台账**；W 账内 30/115=26.1%，账外 85（73.9%）；`B-001..B-010`、`D-001..D-010`、`V-001..V-017`、`P1-x`、`P2-x` 在 TUNING-PLAN **全部 0 命中**；门禁/监控/音频/thirdparty/仓库治理全在方案外 | ✗ 未做到 | §0.5 总账 **T-001…T-108**（8 列：ID/组/事项/优先级/状态/来源依据/跟踪记录/更新）；115/115 W 映射到 T；11 条未落 docs 的诉求逐条处置（§4）；新发现的文档漂移/根残留/新门禁验证/归因缺口也各得 T 编号 | ✓ |
| R2 | 方案所有事项跟踪情况必须有记录 | 只有分散局部台账：CARS 车次（12-07~12-18 仅随机 task id，无统一号）、BACKPORTS 状态（全 candidate）、DECISIONS 已采纳、VERDICTS；TUNING-PLAN 无状态列、无记录列；STATUS §7 待办已过时且无编号 | △ 部分 | 每条 T 有 `状态`（DONE/DOING/NEXT/TODO/BLOCKED/CANCELLED）、`跟踪记录`（必填，待办写待开始/依赖/待定）、`更新日期`；`plan_status.py` 对空字段/非法状态/重复 ID 一律 exit 2 | ✓ |
| R3 | 所有工作在其中编号、整体统计、每轮计算总完成百分比 | 从未计算过任何总数/完成率；无每轮进度记录；两套互不引用的序号（TUNING "车 1–7/步 1–6" vs CARS `P1-x/P2-y`）；review 的 P0-1…4 无持久编号 | ✗ 未做到 | 总数 108（有效 108，CANCELLED 0）；完成率公式双口径写入 §0.1；**每轮收尾强制** `python mainline/scripts/plan_status.py --render --note "…"`，本轮 `R-20261220-01` = **65/108 = 60.2%** 已入 §0.4；AGENTS 铁律 13 | ✓（历史轮次无 %，见 §5 局限） |
| R4 | 不允许方案之外账外事项，所有工作必须有方案出处 | 账外 85/115（73.9%）：12-07~12-12 早期试错/蓝屏线 35、上游互动与跨项目 21、升级/工具链 8、自动化/监控/审计 5、仓库治理/交接 12、音频 1、P1 实跑状态 3；另有 11 条用户诉求 0 命中 | ✗ 未做到 | 85 条账外 W 已全部补录 T（DONE 附证据/未闭环记状态）；6 条规程类 T（上游直推/陈述事实、英文路径、UAC、放权、南大源跨项目、豁免说明）+ S7-009 误报处理；AGENTS 铁律 13 写死"禁止账外工作、新发现当轮入账"；本轮自身新发现（根残留、文档漂移、watch 实车验证、B0 归因缺口）即当轮入 T-032/T-033/T-075/T-076 等 | ✓（持续约束靠脚本+铁律） |
| R5 | 基于优先级的任务队列，全部编号事项都在队列 | 无统一编号、无队列；只有 TUNING-PLAN 文字顺序与 CARS §"待发"表（仅 P1-4…P2 部分），B/D/V 全不在内 | ✗ 未做到 | §0.2 队列由脚本从总账生成（**108 行含全部 T-001…T-108**；P0→P4、状态序、ID 排序），禁止手改；`--check` 若队列缺项/多余即 exit 2；open P0 空、open P1 = T-069/T-075/T-068/T-100/T-101 | ✓ |

## 3. 全轮次覆盖表（按日期）

| 日期 | 用户消息 原始/去重 | W 数 | 机制建立前 方案编号 | 现映射到 T（去重） |
|---|---|---|---|---|
| 12-07 | 23 / 22 | 14 | 无（方案未诞生） | T-001,T-028,T-042,T-043 |
| 12-08 | 19 / 19 | 15 | 无 | T-009,T-029,T-042,T-043,T-044 |
| 12-09 | 21 / 21 | 7 | 无 | T-001,T-042,T-043,T-046 |
| 12-11 | 15 / 15 | 5 | 无 | T-043,T-044,T-058 |
| 12-12 | 3 / 3 | 3 | 无 | T-029,T-043,T-046 |
| 12-13 | 8 / 7 | 3 | 无 | T-044,T-050 |
| 12-14 | 4 / 3 | 2 | 无 | T-045,T-047 |
| 12-15 | 25 / 24 | 9 | 无 | T-043,T-045,T-047,T-102 |
| 12-16 | 9 / 9 | 5 | 无 | T-046,T-048,T-060,T-102 |
| 12-17 | 6 / 5 | 3 | 无 | T-046,T-049 |
| 12-18 | 1 / 1 | 1 | 无 | T-102 |
| 12-19 | 45 / 44 | 34 | 方案 19:55 才起草；此前无编号 | T-001,T-002,T-004…T-009,T-012,T-016,T-018,T-021…T-024,T-029,T-050…T-056,T-061…T-065,T-102,T-106 |
| 12-20 | 15 / 14 | 14 | 01:17 才达成首个过门；无编号 | T-007,T-011,T-013…T-015,T-017,T-019,T-020,T-030,T-032,T-057,T-066…T-069,T-075,T-088,T-100,T-101,T-104 |
| 合计 | 195 / 188 | 115 | 账内 30（26.1%） | 115/115 映射（W 覆盖校验通过） |

> 附：S8（spaces 相邻会话 14 条）不在本项目 7 目录口径内，已单列；S2/S3/S4/S6 为同账号异题会话（DLSS5/GTA5、Rockstar 服务、RDR2 mod、Strata），已列豁免（T-041 规程行）。

## 4. 账外事项与未落档诉求的处置

### 4.1 账外 W（85 条）按类处置

| 类别 | 条数 | 代表 W | 处置（补录 T 例） |
|---|---:|---|---|
| 12-07→12-12 早期试错/蓝屏/版本 | 35 | W-001–W-036 | T-035 早期诊断与调参、T-036 蓝屏族、T-042 版本评估、T-044 上游 #2568、T-043 #6615、T-001 工具链 |
| 上游互动与跨项目调研 | 21 | W-037–W-067 | T-044 #2568、T-043 #6615、T-045 自修评估、T-046 DMCA、T-048 修复定位、T-050 VODKA 对照/跨项目、T-102 持续跟踪 |
| 升级评估/工具链/探针前分支 | 8 | W-069–W-072 等 | T-042、T-001、T-049 取证/历史分支、T-059 探针 |
| 自动化/监控/审计落地 | 5 | W-096,W-100,W-107,W-108,W-110 | T-006 car_gate、T-008 fps_monitor、T-013/T-014 thirdparty、T-007 门禁修复、T-011 upstream watch |
| 仓库治理/交接/环境 | 12 | W-089–W-094,W-105–W-115 | T-012 建仓、T-016 public、T-017 分支、T-018 镜像、T-021–T-025 交接/UI、T-019/T-020 假 CI/保护、T-030 审计、T-032 根残留 |
| 音频 per-app | 1 | W-098 | T-004 |
| P1 实跑（P1-2重发/2b/2c） | 3 | W-101–W-103 | T-065、T-066、T-067（连同 P1-3→T-068 等） |

### 4.2 用户消息中"未落 docs"的 11 项（子 agent §4）

| # | 消息 | 原话要点 | 处置 |
|---|---|---|---|
| 1 | S7-031 | 任务机制五条 + 全轮次 review | **本轮落实**：§0 总账 + plan_status.py + 本报告（T-025/T-026） |
| 2 | S7-009 | 银行卡误报条目 + 误建空目录处理 | T-034（核查：为存档槽位过 Luhn 的**误报**，校验器已加首字符/白名单/selftest；误建目录 12-12-13 核实不存在） |
| 3 | S1-063 | 不要问、直接推上游 | T-036 规程（授权） |
| 4 | S1-084 | 发帖以陈述事实为主 | T-036 规程（同一行） |
| 5 | S1-018 | 文件名/路径改英文字符 | T-037 规程 |
| 6 | S1-125 | UAC 已关、可管理员权限 | T-038 规程 |
| 7 | S1-108 | 蓝屏已自行解决、不要再问 | 并入 T-036 描述与记录 |
| 8 | S7-027/028 | 交给你自主决定下一步 | T-039 规程 |
| 9 | S1-034 | 用 klbf 存档启动 | 已由 W-024（存档替换）与 T-035 覆盖；一次性、已过时，不另立 |
| 10 | S5-003 | 南大镜像，记住 | T-040 规程（属 166/open-webui 异题会话；已入用户级 MEMORY，跨项目不在本项目方案范围，只登记） |
| 11 | 异题小会话 S2/S3/S4/S6 | 其它项目问题 | T-041 规程豁免（非本项目工作；原样保留在用户消息子报告） |

## 5. 本轮进度快照（`plan_status.py --render` 实测）

- 总账 **108** 项：DONE **65** / NEXT **2** / BLOCKED **4** / TODO **37** / DOING 0 / CANCELLED 0；**总完成率 = 65/108 = 60.2%**（加权同 60.2%）。
- 按优先级：P0 5 项（全 DONE）；P1 14 项（DONE 9）/ P2 11 项（DONE 0）/ P3 24 项（DONE 5）/ P4 54 项（DONE 46）。
- 队列最前的未完成（§0.2 生成顺序）：**T-069**（决定 P1-3 去留并执行，NEXT，P1）→ **T-104**（上游/三方快照复核，NEXT）→ 随后 P1 的 BLOCKED：T-068（P1-3）、T-100（rebase 68 提交）、T-101（rebase 后重建复验）。
- 未完成 43 项分布：P1 5 · P2 11 · P3 19 · P4 8；BLOCKED 4 项均需机主决定/GitHub 设置（P1-3 去留、rebase、rebase 重建、CI 假排队）。
- 本轮变更：新增 T-025/T-026（机制与审计，DONE）、T-032/T-033（根残留/文档漂移，TODO）、T-075（新门禁实车验证，TODO）、T-076（B0 归因补算，TODO）、T-036…T-041（6 条规程，DONE）、T-034（S7-009 处理，DONE）。

## 6. 局限与"举一反三"（机制层面已写入 §0.1 / AGENTS 铁律 13）

1. **完成率 ≠ 目标成功率**：DONE 表示"事项已执行并记录"（失败车次如 P1-1/P1-2 亦 DONE）；Phase 1 目标（B0 过门）在 T-067 记 DONE，但 Phase 2/3 未开始，目标层面的真实进度应看未完成项与结论，不看 60.2% 单一数字。
2. **历史轮次无法补算每轮 %**：12-07→12-20 02:58 没有编号与分母，追溯计分不可得；基线从 `R-20261220-01 = 60.2%` 起，§0.4 只追加后续轮次。
3. **关键词法判定是近似**：旧"账内 30/账外 85"以主题词子串命中为准（已有命中词/零命中文档存证），可能存在同词异义；本轮以 W→T 显式映射为最终口径（115/115）。
4. **执行约束**：机制能否持续取决于每轮收尾实际运行 `plan_status.py --render`；已写入 AGENTS 铁律 13 与 §0 声明；GitHub CI 因自托管 runner 缺失（T-019）无法自动挡，需本地 fail-closed。
5. **被巡检出的历史卫生问题已入账而非就地掩盖**：根目录残留（T-032）、文档漂移（T-033：VERDICTS V-015、RUNBOOK §5 push 写法、PROJECTS 复查时间）、`Larp-ringprobe` 过时 user.ps1（取证版可接受，记录于 W-079/T-009 相关）均有跟踪。
6. **未闭环事项已全部在队列**：包括 02:00 review 的 4 项 P0 全部 DONE；剩余 P0 无。机主下一步只需看 §0.2 队列前几行（T-069 → T-075 → T-068/T-100/T-101）。

## 7. 交付物与证据

- 唯一依据：`docs/TUNING-PLAN.md` §0（总账 108 行、队列 108 行、进度、历史表）— 镜像 `mainline/TUNING-PLAN.md`
- 校验器：`mainline/scripts/plan_status.py`（`--render` 刷新/追加；默认 `--check`；任一不一致 exit 2）
- 原始审计：`albus/audit-all-rounds-user-messages-20261220.md`（471 行）、`albus/audit-all-rounds-work-inventory-20261220.md`（382 行）
- 构建/映射脚本：`albus/build_plan_ledger.py`（含 W 覆盖断言 `--check-w` 逻辑）、`albus/apply_plan_ledger.py`
- 规则：`gta6-larp-mainline/AGENTS.md` 铁律 13、§4 指向队列


---

> **R-02 更新（2026-12-20 03:19）**：自主推进后总账 109 项（新增 T-109 rebase 基线复验），CANCELLED 5（D-011：P1-3..P1-7），有效 104，DONE 72 → 总完成率 **69.2%**；`plan_status.py --render` 已追加 §0.4 `R-20261220-02`。（本报告的"建前 0/5"与 W 统计为 03:10 时点，仍成立。）


> **R-03 更新（2026-12-20 03:31）**：机主 03:21「今天暂不开车」→ 车相关 10 项转 BLOCKED；完成 T-032（根残留归档）、T-105（digest 保留策略 D-015）、T-015（622 条三分诊完成：313+256+53）、T-099（优先级重排 D-014）并新增 T-110…T-120 候选；总账 120 项、有效 115、DONE 76 → **66.1%**（`R-20261220-03`）。

> **R-04 更新（2026-12-20 03:41）**：离线轮：T-110/T-112/T-113 实测不可直接移植 → 降 P3/BLOCKED（D-016）；T-114/T-115/T-117 初评留 P2 TODO；**T-118 已适配落码 `5cd730ca`**（host.rs queue_progress 7 处，`cargo check` rc=0；未入部署 exe，T-118 DOING 待实车复验，D-017）。总账 120 项、DONE 76、DOING 1、有效 115 → binary 66.1% / weighted 66.5%（`R-20261220-04`）。

> **R-05 更新（2026-12-20 03:50）**：离线轮：**T-114 适配落码 `119856cb`**（rt.rs 直接 trace 可见性；`cargo check` rc=0、3/3 单测 pass；未入部署 exe，DOING 待实车）；T-115/T-117 评估后降 P3/BLOCKED（D-018）；T-110/112/113 维持 P3/BLOCKED。总账 120 项、DONE 76、DOING 2（T-114/T-118）、有效 115 → binary 66.1% / weighted 67.0%（`R-20261220-05`）。

> **R-06 更新（2026-12-20 04:00）**：离线轮：T-096 ReVive 判 already-in-baseline（本树本就不排序，D-014 首候选作废）；T-120 评估池收口（LMB/Aetos/PANDIK/tequila/Allan），新增 T-121/T-122/T-123；关闭 T-090/092/093/094/096/120；T-119 降 P3/BLOCKED。总账 123 项、DONE 82、DOING 2、有效 118 → binary **69.5%** / weighted **70.3%**（`R-20261220-06`）。

> **R-07 更新（2026-12-20 04:10）**：离线轮：T-091 BedLarp 评估完成（7/11 已在基线，余位 → T-124 env-only）；T-121 实测收口（blob 缓存 175.7MB/154k 小文件，不立项；IoRing 本树已有 dstorage HLE）；T-122 LMB bounds 设计完成（DOING，next 落码）。关闭 T-091/T-121；新增 T-124。总账 124 项、DONE 84、DOING 3、有效 119 → binary **70.6%** / weighted **71.8%**（`R-20261220-07`）。

> **R-08 更新（2026-12-20 04:19）**：离线落码 **T-122** `52ac8a2c`（`lower.rs` `group_derived`+`bounds` 夹取，+162/-9；2 单测 pass，lib 487 pass/2 既有基线失败；Cache: FULL 下次 shader cache 全重建；未入部署 exe，DOING 待实车）。总账 124 项不变：DONE 84、DOING 3、有效 119 → binary **70.6%** / weighted **71.8%**（`R-20261220-08`）。

> **R-09 更新（2026-12-20 04:22）**：关闭 T-095（120fps 可 env 用，UI/UX 项不做）；T-123 评估后降 P3/BLOCKED（Aetos 方案需改返回 Arc + 7 调用点，纯 perf 无实测热点）；`cargo check -p larp --release` rc=0 复核 T-114/T-118/T-122 组合可编译（未重建 exe）。总账 124：DONE 85、DOING 3、有效 119 → binary **71.4%** / weighted **72.7%**（`R-20261220-09`）。

> **R-10 更新（2026-12-20 04:36）**：离线轮：T-084 静态取证完成（`albus/ring-release-recon-20261220.md`：dtor 0 命中已解释=内联于 `0x4F67B10`；真实释放链与 generation 布局；可 hook 6 点；ring 相关性仍待活车）；新增 T-125 活车只计数探针（BLOCKED）；T-083 收口。总账 125：DONE 87、DOING 3、有效 120 → binary **72.5%** / weighted **73.8%**（`R-20261220-10`）。

> **R-11/R-12 更新（2026-12-20 12:00–12:40）**：R-11 发车 P2-1（PID 5588，087E967E，`LARP_FRAME_RATE=60`；T-075/T-109/T-077→DOING），新增 T-126 第三方候选池（P3/TODO），D-024 整体重编译前先问机主；R-12 上下文治理（T-127 DONE，D-025：context_guard.py、铁律14、检查点、`.workbuddy` junction）。总账 127：DONE 88、DOING 6、TODO 10、BLOCKED 18、CANCELLED 5、有效 122 → binary 72.1% / weighted 74.6%（R-12）。

> **R-13 更新（2026-12-20 13:50）**：车 1（PID 5588）结束并收口：watch PASS（world 105.5min）；615 样本 median 34.3 fps（≥30 82.8%）→ P2-1 采纳保留 60，B0→B1；T-075/T-109/T-077 DONE；退出=外部强杀非崩溃（无 WER/dmp，日志停于正常行，marker 残留；D-026）；新增 T-128（pre 查 safe-mode.marker，DONE）与 T-129（cache 丢 1 条 P4 TODO）。总账 129：DONE 92、DOING 3、TODO 11、BLOCKED 18、CANCELLED 5、有效 124 → binary **74.2%** / weighted **75.4%**（`R-20261220-13`）；open P0/P1 均无。

> **R-19 更新（2026-12-20 14:55，车中离线）**：T-126 候选池核实 DONE（`albus/candidate-pool-verify-20261220.md`，0 新立项 0 入池，PROJECTS 勘误注记）；watch 增量分诊（`albus/watch-delta-triage-20261220.md`：Jaxe 37/Aetos 2/vodka-rdna 1/XSEmu 1/tequila 300 粗分）；新增 T-134（P2，watch compare≥250 cursor 卡死）、T-135（Jaxe mesh TEXCOORD 白名单，Cache FULL）、T-136（FSR proxy 守卫）、T-137（Aetos early copy）、T-138（cable 屏障条件触发）、T-139（junction 存档）、T-140（tequila 0.5.0 补分诊）；T-097/T-098/T-102/T-129 记录更新。总账 140：DONE 95、DOING 4、TODO 17、BLOCKED 19、CANCELLED 5；有效 135 → binary **70.4%** / weighted **71.9%**（`R-20261220-19`）。未动运行中车 PID 17840。

> **R-22 更新（2026-12-20 15:57）**：车 2（P2-2，PID 17840，ultra quality）依机主令 15:56:42 优雅停车：世界内 120min，median 23.6、15:25 起骤降至 ~5.8fps 并伴显存超预算 0.8–1.2GB（无故障），判 FAIL → 已回落 `quality`（B1 不变）；T-078 DONE。T-140 tequila v0.5.0 284 条分诊 DONE（`albus/triage-tequila050-20261220.md`），新增 T-141…T-145；总账 145：DONE 99、DOING 3、TODO 19、BLOCKED 19、CANCELLED 5；有效 140 → binary **70.7%** / weighted **71.8%**（`R-20261220-22`）。

> **R-25 更新（2026-12-20 16:30）**：T-142 落码 `7b1999f5`（tequila 115680e65b 适配，fence null-event wait + asked/signal_coming/spin_until/rewind；Cache NONE；check rc0，fence 12/12、framewaits 2/2、late_signal 1/1）→ T-142 DOING（待部署实车）。总账 146：DONE 99、DOING 4、TODO 19、BLOCKED 19、CANCELLED 5；有效 141 → binary **70.2%** / weighted **71.6%**（`R-20261220-25`）。

> **R-26 更新（2026-12-20 16:55）**：T-135 落码 `489d4ca9`（Jaxe ee1edaa410 适配：`larp-shader` emit/lower.rs+mod.rs+host.rs 6 组超大 mesh 输出按 OSG1/ISG1 白名单裁未用 TEXCOORD，36 处测试 Parts 补字段，omit_texcoords_tests 1/1，mesh_outputs.rs 编译 1 ignored，lib 490/2 预存；Cache FULL）→ T-135 DOING（待问机主部署+实车）。总账 146：DONE 99、DOING 5、TODO 18、BLOCKED 19、CANCELLED 5；有效 141 → binary **70.2%** / weighted **72.0%**（`R-20261220-26`）。

> **R-27 更新（2026-12-20 17:05）**：机主 16:51 授权重建决策 → T-135 真缓存+D3D12 集成测试 6/6 通过；批量重建并部署 exe `80FBCE8F`（36,044,800B，`--help` rc0，无探针，含 T-114 `119856cb`/T-118 `5cd730ca`/T-122 `52ac8a2c`/T-142 `7b1999f5`/T-135 `489d4ca9`）到 Larp-prod；car_gate+car_baseline 升 B2，`pre` = READY。总账 146：DONE 99、DOING 5、TODO 18、BLOCKED 19、CANCELLED 5；有效 141 → binary **70.2%** / weighted **72.0%**（`R-20261220-27`）。

> **R-28 更新（2026-12-20 17:06）**：发车实车 P2-3（PID 25244，exe 80FBCE8F/B2，含 T-114/T-118/T-122/T-142/T-135 首次实车）——pre READY、post PASS；watch 75min + fps_monitor 180min + GPU-Z CSV（`albus/gpu_watch_20261220_1705.csv`）后台；T-146 遥测→DOING。总账 146：DONE 99、DOING 6、TODO 17、BLOCKED 19、CANCELLED 5；有效 141 → binary **70.2%** / weighted **72.3%**（`R-20261220-28`）。

> **R-29 更新（2026-12-20 18:10）**：车 P2-3（PID 25244，exe 80FBCE8F/B2）世界 47.0min/275 样本 median 31.5、过 35min 门后 17:54:18 GPU TDR（0x887A0006+WATCHDOG 0x141，page fault 0xa21170000）判 FAIL；根因分析 `albus/crash-analysis-pid25244-20261220.md`：T-135（崩溃对未触发）/T-122/T-118 机制排除，T-142 低嫌疑，T-114 唯一机制嫌疑（~10–15%）；建议保留 80FBCE8F 复跑一车、再炸→回滚 087E967E + T-114→T-142 二分（待机主决策）；T-146 遥测无降频/过热前兆、骤降未复现。总账 146：DONE 99、DOING 6、TODO 17、BLOCKED 19、CANCELLED 5；有效 141 → binary **70.2%** / weighted **72.3%**（`R-20261220-29`）。

> **R-30 更新（2026-12-20 18:45）**：机主 18:39 决定车 P2-3「暂时认为过门接收」（D-037）→ T-114/T-118/T-122/T-135/T-142 DONE（停止规则保留：复现 0x887A0006/page fault 即回滚 087E967E + T-114→T-142 二分）；T-137 评估不移植 DONE（`albus/eval-T137-aetos-early-copy-20261220.md`：B1/B2 copy-batch=0 空操作、copies 0.2ms 上限 ≤0.7%）；T-136 落码 `60f4520d`（Jaxe 9ebc3c8c97 FSR proxy 双查 device removed，fsrfg 8/8，Cache NONE）→ DOING 待重建批准；新增 T-147（面包屑带 runs + WATCHDOG dmp VA 归属）。总账 147：DONE 105、DOING 2、TODO 16、BLOCKED 19、CANCELLED 5；有效 142 → binary **73.9%** / weighted **74.6%**（`R-20261220-30`）。

> **R-31 更新（2026-12-20 18:58）**：统筹重编+发车：T-141 落码 `b0908a8c`（tequila b6c9fca526/LMB v0.7.0 `unseen_when_empty`，made.rs +160/-3，Cache FULL，新单测 1/1，lib 491/2 预存）→ DOING；T-143 评估完成（门槛未过，保持 TODO 条件触发，`albus/eval-T143-tequila-scan-blocks-20261220.md`）；批量重建 exe `7D45F8FA`（含 T-136 `60f4520d` + T-141 `b0908a8c`）部署 Larp-prod，基线 B3，`car_gate pre` READY（先停 wallpaper64 过门禁）、`post` PASS；发车车 P2-4 PID 8632（GPU-Z `albus/gpu_watch_20261220_1858.csv` + watch 75min + fps_monitor 180min 后台；源哈希级 Cache FULL 但 by-blob 复用，23:14:34 进世界（37.2fps））。总账 147：DONE 105、DOING 3（T-136/T-141/T-146）、TODO 15、BLOCKED 19、CANCELLED 5；有效 142 → binary **73.9%** / weighted **75.0%**（`R-20261220-31`）。

> **R-32 更新（2026-12-20 19:52）**：车 P2-4（PID 8632，exe 7D45F8FA/B3）世界 21.3min median 33.2 后 19:38:07 崩 0xC0000005（exit -1073741819）未过门 FAIL：PDB 符号化 = mimalloc `_mi_page_free_collect` 采跨线程空闲链表第 98 节点读坏 next（0x8928befa00），业务帧 `program_text`←`note_program`(DRED)←`execute_indirect`；宿主堆破坏检测点，非 TDR，T-141≈95%/T-136≈99% 排除（`albus/crash-analysis-pid8632-20261220.md`）。新增 T-148（P2 宿主堆/mimalloc 损坏诊断）；按 D-039 不回滚 B3，19:51:24 原样再发车 P2-5（PID 9144，pre READY、post PASS，watch+fps_monitor+GPU-Z 后台）。总账 148：DONE 105、DOING 3、TODO 16、BLOCKED 19、CANCELLED 5；有效 143 → binary **73.4%** / weighted **74.5%**（`R-20261220-32`）。

> **R-33 更新（2026-12-20 21:08）**：车 P2-5（PID 9144，exe 7D45F8FA/B3 重复车）75min watch **PASS**——19:52:39 进世界、20:27:52 过 35min 门、世界 74.5min、293 样本 median **34.3 fps**/min 27.4、faults none；GPU-Z 4581 行无降频/过热/功耗前兆；无 ERROR/链接失败/AV（mimalloc AV 未再现）。**T-141 → DONE**（实车过门接收），B3 接收；T-136 DOING（opt-in proxy 未开）；T-146 DOING（soak 中，fps_monitor 至 ~22:51）。总账 148：DONE 106、DOING 2、TODO 16、BLOCKED 19、CANCELLED 5；有效 143 → binary **74.1%** / weighted **74.8%**（`R-20261220-33`）。

> **R-34 更新（2026-12-20 22:53）**：车 P2-5（PID 9144，7D45F8FA/B3）180min soak 收尾（世界 179.2min、1034 样本 median 32.0/p10 27.2/p90 37.8/min 23.3、faults none）；GPU-Z 10874 行 clock 3141–3226MHz/temp 47–57°C/hotspot≤79°C/power 中位 253W/VRAM 专用 max 15769MB/load 96–100% 无前兆；日志 7 WARN（含 1 条 regions 良性）、0 ERROR/0 AV/无骤降 → T-146 DONE（遥测判别：不支持热/功耗节流，P2-2 骤降仅 ultra-quality 且未再复现）；T-148 TODO（3h 未复发）；车 22:52 仍健康（25 fps/7680 draws）继续 soak。总账 148：DONE 107、DOING 1（T-136）、TODO 16、BLOCKED 19、CANCELLED 5；有效 143 → binary **74.8%** / weighted **75.2%**（`R-20261220-34`）。

> **R-35 更新（2026-12-20 23:26）**：车 P2-5（PID 9144，7D45F8FA/B3）soak 终局：world 213min（sessionwatch 212 分钟 median 31.0/min 23.3/max 51.1；7 WARN 含 1 regions 良性、0 ERROR）后 23:25:45 崩 0xC0000005 at larp-image-b99f876b74d4a77f.dll+0x25d8833（read 0x6ad09640c reserved、栈全 title 映像）→ 既知 title 映像 AV（#2568 族新数据点；非 TDR、非 T-148 mimalloc），记入 T-102/T-148 记录；T-141 DONE/B3 过门 PASS 不变；T-148 TODO；GPU-Z 已停 CSV 4.94MB；终版日志归档 `car_archive_20261220-195124-pid9144-final` + dump 113MB；无残留进程。总账 148：DONE 107、DOING 1（T-136）、TODO 16、BLOCKED 19、CANCELLED 5；有效 143 → binary **74.8%** / weighted **75.2%**（`R-20261220-35`）。

> **R-36 更新（2026-12-20 23:45）**：T-147 落码 `4cbd1985`（host.rs +43/-1，Cache NONE；fail() 带 in_flight_runs 给 DRED removal_data；cargo check rc0、单测 1/1、diff --check 干净）→DOING（余 WATCHDOG dmp 解析）；T-148 研究完成（`albus/t148-mimalloc-research-20261220.md`：crates.io 无新版、#1496 同栈根因应用 UAF、3.4.x 修复点不合本栈 → 不升级；下一步 env 对照 / 复发时 secure 诊断构建）→DOING；重建部署 exe `510DCDF6`（B4=T-147 diag，Cache NONE，36,078,592B，备份 albus/larp-prod-510DCDF6.exe，回滚 7D45F8FA；car_gate/baseline 升 B4，env diff 0，pre READY）；发车 P2-6 PID 11876（23:41:29 起，post PASS，23:42:32 进世界；watch 75min + fps_monitor 180min + GPU-Z `albus/gpu_watch_20261220_2341.csv` 后台）。总账 148：DONE 107、DOING 3（T-136、T-147、T-148）、TODO 14、BLOCKED 19、CANCELLED 5；有效 143 → binary **74.8%** / weighted **75.9%**（`R-20261220-36`）。

> **R-37 更新（2026-12-21 00:22，只排队不动车/不重编/不发车）**：T-147→DONE（余项 WATCHDOG dmp 归属实测不可行：`albus/t147-watchdog-dmp-finding.md`；PAGEDU64 小转储 649,746B、0x141、`0xa21170000` 零命中、无 VA 表）；T-144/T-145 评估完成（`albus/eval-T144-T145-tequila-20261221.md`）：T-144 仅 25% hunk 可原样且收益被 `streamed.rs:243` 折半 → 不移植保持 TODO；T-145 音频半缺 `larp-opus`/`third-party`，BCPack-only 无瓶颈证据（bcpack/bc7 0 命中、dstorage 解码缓存 25963 条/3590MB）→ 不移植保持 TODO。总账 148：DONE 108、DOING 2（T-136、T-148）、TODO 14、BLOCKED 19、CANCELLED 5；有效 143 → binary **75.5%** / weighted **76.2%**（`R-20261221-37`）。车 P2-6 仍运行中（未动）。

> **R-38 更新（2026-12-21 00:30）**：P2-6（PID 11876，B4 510DCDF6）过门接收（D-044：23:42:32 进世界→~00:17:32 过 35min 门→00:23:33 误点退出；world 41.0min、240 样本 median 29.9、5 启动期 WARN、0 ERROR、无崩溃/TDR/AV；T-147 实车 DONE、B4 接收；归档 `albus/car_archive_20261220-234158-pid11876/`）；car_gate 扩 `LARP_*|MIMALLOC_*` 环境计数+dot-source（回归 0/1 diff 均 READY）；T-148 单变量 env 对照发车 P2-7（PID 22144，B4 原 exe 不重编，`MIMALLOC_PAGE_RECLAIM_ON_FREE='-1'`，备份 `user.ps1.bak-B4-20261221-0028`；pre READY/post PASS；GPU-Z+watch+fps_monitor 后台）。总账 148：DONE 108、DOING 2（T-136、T-148）、TODO 14、BLOCKED 19、CANCELLED 5；有效 143 → binary **75.5%** / weighted **76.2%**（`R-20261221-38`）。
> **R-39 更新（2026-12-21 00:55，只排队不动车）**：watch 刷新（`origin/main` 08d3ea99→21dda7b2cc +41 提交；三方 +68 代码提交）；分诊 `albus/upstream-delta-triage-20261221.md`（P1 4/P2 8/WATCH 16/SKIP 13，全不触 shader 源=无 Cache FULL）与 `albus/watch-r39-triage-20261221.md`（候选 2）；入账 **T-149..T-162**（全 TODO 排队）+ T-102 记录；D-046 定策略=选择性 cherry-pick 分批（Batch-1 #484+#506；Batch-2 #407+#461+#438[+#469]；Batch-3 #414+#476+#475；#128 单独诊断批；#370/#526 后置）。车 P2-7（PID 22144）运行中未动：00:50 world 21.8min、median 28.8fps、0 fault。总账 162：DONE 108、DOING 2（T-136、T-148）、TODO 28、BLOCKED 19、CANCELLED 5；有效 157 → binary **68.8%** / weighted **69.4%**（`R-20261221-39`）。
> **R-40 更新（2026-12-21 01:17，不动车推进）**：Batch-1 落码 **T-149** `6ae68eb6`（上游 `4df5b314` #484，resource.rs/texevents.rs，逐字节一致零适配，cargo check rc0，held_texture_tests 13/0/1 + texevents 39/0，Cache NONE）与 **T-150** `32e4db47`（上游 `3208b5d6` #506，after.rs，逐字节一致，check rc0，after::tests 3/0，Cache NONE）→ 两项 TODO→DOING（待机主批重编 + 单变量车）。车 P2-7（PID 22144）01:03:54 过 35min 门（world 35.2min），01:17 world 48.6min、279 样本 median 28.1fps、0 fault、0 TDR/AV，继续 soak；未动实例。总账 162：DONE 108、DOING 4（T-136、T-148、T-149、T-150）、TODO 26、BLOCKED 19、CANCELLED 5；有效 157 → binary **68.8%** / weighted **70.1%**（`R-20261221-40`）。
> **R-41 更新（2026-12-21 01:38，不动车推进）**：机主 01:19 令「所有都要」→ **D-048** 撤销 D-046 选择性策略；上游全量 merge `4a0d0e6f`（origin/main `21dda7b2cc`，41 提交全取；0 冲突；91 文件 +12063/-1390；cargo check rc0；loader/gpu/shader 定向测试全绿；fork 差量 T-114/118/122/135/136/141/142/147+LARP_WINDOW_AT+AMD defaults 全保留，vs origin/main 代码仅 17 文件 +1190/-85）。T-151..T-160（10 项）随并入 TODO→DOING（待重编+单变量车，须机主批）；新增 T-163（DONE）。车 P2-7 未动：01:03:54 过门，01:38 world 69.2min、399 样本 median 30.1（过门后 33.7）、0 fault。总账 163：DONE 109、DOING 14（T-136、T-148、T-149..T-160）、TODO 16、BLOCKED 19、CANCELLED 5；有效 158 → binary **69.0%** / weighted **73.4%**（`R-20261221-41`）。
> **R-42 更新（2026-12-21 01:45，依机主令收工）**：车 P2-7 优雅停车（01:39:39 WM_CLOSE → 01:39:41 退出；D-049）：world 70.95min（01:03:54 过门）、409 样本 median 30.1（过门后 33.7）、0 fault、0 ERROR/AV/TDR；T-148 DOING→TODO（未复发＝弱证据）；user.ps1 还原 B4（sha16 8E6EF5A4；car_gate pre READY 0 diff）；GPU-Z 停、监控进程退；归档 albus/car_archive_20261221-002804-pid22144-final/。总账 163：DONE 109、DOING 13（T-136、T-149..T-160）、TODO 17、BLOCKED 19、CANCELLED 5；有效 158 → binary **69.0%** / weighted **73.1%**（`R-20261221-42`）。
> **R-43 更新（2026-12-21 20:45，不动车）**：二轮 watch（上游 21dda7b2cc→ba7841bca4 +31；三方 +306）；全量 merge `bbb81966`（31 提交；0 冲突+2 人工解：perf_parity 双臂 / lower.rs #550 `title.is_none()` 门控保 T-122；Cache FULL 3/PARTIAL 3；cargo check rc0；fork 差量 17 文件 +1204/-88）；合并后新 TDR 回归 **T-177**（p4_4_wave64_emulation_readfirstlane_pair_and_ballot_dedup，0x887A0006）根因 #550 wave_base/guard_wave_counter，A1 失败→A2 恢复 pre-#550 wave_base `dc42583c`（shader lib 511/2 既有 WARP/7 ignored，p4_4 0.17s pass，perf_parity 1/1）→ DONE；T-116 BLOCKED→TODO（`LARP_NATIVE_COMPUTE_QUEUE=1`）；新增 T-164..T-177（T-164..167 DOING，T-168..176 TODO）；总账 177：DONE 110、DOING 17、TODO 27、BLOCKED 18、CANCELLED 5；有效 172 → binary **64.0%** / weighted **68.9%**（`R-20261221-43`）。
> **R-44 更新（2026-12-21 20:50，统筹重编+发车）**：机主 20:42 解禁重编+发车；B5 exe `D64D77A2`（36,698,112B，HEAD 3e9630bf = 两轮上游 72 提交 + T-177 A2 回退 #550 wave_base；Cache FULL）构建 1m42s、备份/回滚(b4 510DCDF6)齐、car_gate/baseline 升 B5、停 wallpaper64 过 pre READY、原地部署、20:45:56 发车 **P2-8 PID 19032**、post PASS；后台 watch 75min + fps_monitor 180min + GPU-Z 记录中；冷编译 ~27min 预期；总账 177 不变（DONE 110/DOING 17/TODO 27/BLOCKED 18/CANCELLED 5 → 64.0%/68.9%，`R-20261221-44`）。
> **R-46 更新（2026-12-21 21:40，不动车队列推进）**：车 P2-8（PID 19032，B5 D64D77A2）冷编译 24.3min 进世界后 4.1min 崩 0xC0000005 at larp-image+0x55ae14c（read 0x8020；全 title 映像栈）→ 与 crashes.log 历史 3 次同址同栈同字节、v1.3.0/4.6.1 均现 → 既有 #2568 族 title 映像 AV（T-102）第 4 次同址，非 TDR/非 T-148/非 B5 回归签名（GPU-Z 世界段 3124MHz/50°C/216W/12410MB；System 0 事件）；未过门 → T-149..T-160/T-164..T-167 保持 DOING；T-129 再现 113913B memory-budget-spent 1 dropped（第 2 次）；T-169 落码 1b92368c（watch.rs +233/-6，own_read_tests 2 passed，watch:: 28/4ignored，Cache NONE）、T-170 落码 8d0cafd9（mips.rs +243/-16，mips:: 65 passed/3ignored，Cache NONE）→ DOING；总账 177（DONE 110/DOING 19/TODO 25/BLOCKED 18/CANCELLED 5 → 64.0%/69.5%，`R-20261221-46`）。
> **R-47 更新（2026-12-21 21:45，统筹重编+发车）**：机主 21:39 令；B6 `28DE682B`（36,722,176B，HEAD bd5c2fc7 = B5 代码树 + T-169 `1b92368c` watch.rs 无锁读槽 + T-170 `8d0cafd9` mips.rs PieceMasks/cpu_mip0；Cache NONE 热缓存）构建 1m26s、备份/回滚(B5 D64D77A2)齐、gate/baseline 升 B6、pre READY、21:41:58 发车 P2-9 PID 9796、post PASS；watch 75min + fps_monitor 180min + GPU-Z 运行；异常按 D-037/D-053 处理。
> **R-48 更新（2026-12-21 22:24，不动车推进）**：T-173 `0693273c`（比较采样器 reduction 位修复，Cache FULL，4 文件 +44/-12，check rc0 / sampler 7p）与 T-162 `c5ee839d`（first-chance 日志按址限流，Cache NONE，2 文件 +109/-4，check rc0 / crash 29p / runtime_knobs 1p）落码 → DOING（待重编须 D-024）；车 P2-9 22:20 过 35min 门（world 37.2min median 31.7fps 0 fault）；总账 177 → 64.0%/70.1%。
> **R-49 更新（2026-12-21 23:05，车 P2-9 收尾）**：B6 车 P2-9（PID 9796，28DE682B）21:45:03 进世界→22:20:18 过 35min 门（world 35.12）→22:43:38 world 58.5min 崩 0xC0000005 at larp-image+0x55ae14c（read 0x800000020；#2568 族同址第 5 次，非 TDR/非 T-148；336 世界样本 median 31.5fps、0 TDR、5 WARN/0 ERROR、GPU-Z 正常）；T-102 记第 5 次数据点；T-149..T-160/T-164..T-167/T-169/T-170 共 18 项 DOING→DONE；总账 177 → 74.4%/75.3%；频次异常是否二分待机主决策（D-055）。
> **R-50 更新（2026-12-21 23:1x）**：机主 22:54 判 B6 过门接收（D-056）；近两车 fps 对比（P2-9 median 31.5/CV 14.5%/0 TDR；GPU wait 0ms；P2-8 4.3min 短样本）——不劣历史；#2568 调研（上游 DMCA/reset 无修复；本站点=52021 桶表槽值被覆写为 2 的幂，非 ring UAF；9796 dump T 头正常在已提交 RW 区；根治暂不可行、部分缓解可行 → 新 T-178 P2 TODO）；统筹重编 B7 20CAB384（B6 树+T-162+T-173；97s；36.7MB；pre READY/post PASS）并发车 P2-10（PID 15284，源哈希级 Cache FULL 但 by-blob 复用，23:14:34 进世界 37.2fps）；总账 178 → 74.0%/74.9%。
> **R-52 更新（2026-12-21 23:5x）**：GPU-Z 2.68.0→2.72.0（下载文件签名有效、SHA256 与官网一致；tools/GPU-Z.exe 更新、旧版保留、当前车旧进程续写）；机主令尝试 (d) texture_detail 1 level down→default 已落 settings.ini（备份 bak-B7-before-T179d；启动一次性读取，仅下一车生效，待单变量验证 VRAM 风险；其余候选暂不动）→ T-179 DOING；T-180 DONE（GPU-Z）；T-129 记录第 3 次 WARN（日志原文 40470B，修正 404700B 笔误）；车 P2-10（B7 20CAB384，PID 15284）23:49:34.5 过 35min 门（first in-world 23:14:34.5 +35min）（minute 39 33.5fps/0.0ms wait/0 fault）持续 soak；总账 180 → 73.7%/74.9%。
> **R-53 更新（2026-12-22 00:5x）**：不动车推进 T-171 tequila 1ade8a5a12（query/vmcalls +145/-24，Cache NONE，check rc0，query 4p/vmcalls 1p，commit 01d50c43）与 T-176 Jaxe Anti-Lag2 慢调用守卫（antilag +254/-1 + manifest +7 JAXE_AL2_GUARD RUNTIME_ONLY，Cache NONE，antilag 14p/manifest 46p/1ign，commit f3eb7130）落码并复核 → 均 DOING 待重编+车验；总账 180 DONE129/DOING6/TODO22/BLOCKED18/CANCELLED5 → 73.7%/75.4%；车 P2-10 B7 watch 75min 于 00:27 结束 exit 0 = PASS，00:33 world 78min 仍健康（0 fault/0 ERROR/TDR）。
> **R-54 更新（2026-12-22 00:5x）**：不动车推进 T-174（Jaxe 0a067c250c opt-in JAXE_AMD_LOD_FIX 3 像素程序 LOD dither→s_nop；by_hash/emit mod/docs；+111/-1；Cache FULL；commit 3144a3f0；check rc0+2 单测 pass）与 T-178（#2568 world table clear 独立 VEH 诊断 + env 跳过坏桶≤4；新 loader 1120 行/12 tests + hooks/manifest/docs；+1341；Cache NONE；commit 3a2f8570；loader 12/12 pass、cargo check larp rc0；apps larp 单测未跑因链接耗时）→ 均 DOING 待重编+车验；总账 180 DONE129/DOING8/TODO20/BLOCKED18/CANCELLED5 → 73.7%/76.0%；车 P2-10 B7 仍健康 soak world ~102min（watch PASS；0 fault/0 ERROR；编译竞争期 fps 低至~25）。
> **R-55 更新（2026-12-22 01:0x）**：不动车推进 T-175 Jaxe c21cedbc49+ff1979df29+286c459923+f5d13d7d46 体积雾重建历史权重修正（历史半边 4 程序×13 条 4-byte Code 规则；`JAXE_FOG_FIX=1|history` opt-in 默认关；`by_hash/fog_fix.rs` 新 + `by_hash.rs` 接入 + docs env 行；+206/-10；Cache FULL；commit f6866a28；`cargo check` 与 `check --tests` rc0，单测执行/本机 len/fnv 待补）→ DOING 待重编+opt-in 车验；总账 180 DONE129/DOING9/TODO19/BLOCKED18/CANCELLED5 → 73.7%/76.3%；车 P2-10 B7 仍健康 soak world ~108min。
> **R-56 更新（2026-12-22 01:4x，收工）**：机主令停车；P2-10 B7 20CAB384 WM_CLOSE 01:39:54 exit 0：world 145.37min、839 世界样本 median 31.9/p10 24.7/min 22.3、0 fault/0 ERROR/TDR/AV、watch 75min PASS、GPU-Z max 57°C hotspot 78°C VRAM 15680MB；退出汇总 9894 entries dropped（冷译 19466 misses 的 50.8%；T-129 升级重点观察，下次同键启动约半数译文重译）；运行期 texture_detail 仍 1 level down（R-52 default 仅下一车，VRAM 风险上调 T-179）；无 larp/GPU-Z/fps_monitor 残留、car_gate pre READY、归档 albus/car_archive_20261222-0141-pid15284-final；总账 180 DONE129/DOING9/TODO19/BLOCKED18/CANCELLED5 → 73.7%/76.3%；收工。
> **R-58 更新（2026-12-22 19:30）**：按机主令统筹重编+发车：mainline f53db83d 重编 B8 76878B14（131s rc0，含 T-171/T-176/T-174/T-175/T-178）；原地部署 Larp-prod，备份 larp-prod-76878B14.exe（回滚 20CAB384）；car_gate pre READY/post PASS（PID 2060 19:28:37 borderless DISPLAY3）；user.ps1 +LARP_WORLD_TABLE_GUARD=1，19:28:38 日志 T-178 world table clear guard placed site_read 0x55ae14c site_write 0x55ae150 skip=false；settings texture_detail=default 首车生效（T-179 盯 VRAM）；Cache FULL 冷编译；总账 180 → 73.7%/76.3%。

**R-58 过门记（2026-12-22 20:33）**：B8 P2-11（PID 2060，`76878B14`）19:56:04 进世界（冷编译 27.4min）→ **20:31:04 过 35min 门**（fps CSV 20:31:30 world_min 35.27）；208 世界样本 median **38.0fps** / min 20.4（进世界初）/ max 45.1、0 fault、0 ERROR/TDR/AV；GPU-Z 3758 行 VRAM dedicated last 14324 / max **14332MB**（低于 B7 在 1 level down 下的 15680MB，暂未升到风险区）、load max 100%、temp max 57°C；T-129 冷译期 19:31:12 WARN 62234B dropped (1 dropped so far)；T-178 guard placed 日志已证；继续 soak，watch 75min 至 ~20:43。

**R-58 收注（2026-12-22 20:44）**：`car_gate watch` 75min 于 20:44 **PASS（exit 0）**——19:56:14 进世界（positive line）、20:31:16 过门、soak 世界 48.0min；189 世界样本 median 35.6fps/min 20.4、0 fault/0 void、0 ERROR/TDR/AV；GPU-Z VRAM dedicated max **14345MB**（< B7 15680MB）、temp max 57°C；车 PID 2060 未停继续 soak，fps_monitor（至 ~22:29）与 GPU-Z 2.72.0 继续；T-178 guard placed、T-129 62234B dropped 已记。
> **R-59 更新（2026-12-22 21:3x）**：B8 P2-11（PID 2060，76878B14）20:44 watch PASS 后继续 soak，21:22:46 崩于 larp-image+0x26284d5 (0xC0000005 read 0x8091, r8=0x8000 字节锁 RMW)；world 86.7min；历史同址 12-08 pid2596 / 12-19 pid6768 第 3 次；T-178 guard 安装 0 触发（站点不同）→ 新增 T-181（P2 TODO 诊断）；fps median 35.6、VRAM dedicated max 15628、own 13157/budget 13266；0 WARN/ERROR/TDR；归档 car_archive_20261222-1928-pid2060-final、dump 副本 _t2568_tmp/dmp2060.dmp；总账 181 DONE129/DOING9/TODO20/BLOCKED18/CANCELLED5。
> **R-60 更新（2026-12-22 21:37）**：机主过门接收 B8 → T-179/T-171/T-176/T-162/T-173 DONE；下一车 P2-12（PID 10348，B8 exe 76878B14 无重编）单变量 `LARP_NATIVE_COMPUTE_QUEUE='1'`（T-116 DOING；user.ps1 备份 bak-B8-before-R60；pre READY diff=1；post PASS；日志确认 compute uses a COMPUTE queue with DIRECT fallback）；T-129 21:35:15 WARN 115601B dropped；watch 75min/fps_monitor/GPU-Z 2.72.0 运行；总账 181。
> **R-61/R-62 更新（2026-12-22 22:5x）**：P2-12（T-116 `LARP_NATIVE_COMPUTE_QUEUE=1`，PID 10348，B8 76878B14）21:42:18 进世界、22:17:20 过 35min 门、22:46:10 GPU-hang 0x887A0006（world 64.1min）；WATCHDOG 0x141×2+0x117；`12 submissions sent ahead of 276 lists`；VRAM peak 15937MB；机主 22:49「过门接收，不要回滚」→ env 恢复（user.ps1 `LARP_NATIVE_COMPUTE_QUEUE=1`）、T-116 DONE；新增 T-182（TDR 归因 TODO）；T-181 子代理深挖（单 bit 写坏 +0x80，报告 t181-crash-site-analysis-20261222.md）；归档 car_archive_20261222-2135-pid10348-final；账本 182。
> **R-63 更新（2026-12-22 23:2x）**：机主问“相关项目收益（与生产不一样的都算）是否都吃到（尤其 VODKA）”。审计：VODKA 实益 2 项未吃（LARP_FRAME_PACING #2566→T-184；头发灰闪 #4932→T-185），7900/9070XT 光追卡死系其 rc.3 自伤 N/A；官方 larpcity 上游 95 提交 0 合并（P1→T-183）；Darner 纹理整理→T-186；远窗/RDNA4→T-187；vodka-rdna→T-188；小项→T-189；Jaxe 仅 dd7de50 可摘；CNF 无新、Kerosene trainer。T-181 落码 b34f1563（Cache NONE、12 tests）DOING；T-182 DONE（T-116 近似排除）；总账 189 DONE136/DOING5/TODO25/BLOCKED18/CANCELLED5。
> **R-64 更新（2026-12-23 00:3x）**：T-183 上游 95 提交全量 merge e6ccdfa4（Cache FULL，测试钉关 2c563d1f）、T-184 帧节奏 opt-in 610ad5c0（Cache NONE）；B9 exe 0242599C 部署并 00:18:47 发车 P2-13 PID 25336（post PASS，冷编译中）；T-172 由 #637 覆盖 CANCELLED；T-181 已在 exe 仍 DOING；总账 189 DONE136/DOING7/TODO22/BLOCKED18/CANCELLED6。
> **R-65 更新（2026-12-23 01:0x）**：P2-13（B9）进世界 4.3min TDR 0x141 未过门→T-190（P1 DOING；停 graphics list 22 op5 ExecuteIndirect 程序 6d7fe7745ab9c6d8；上游 #6362 同类）；T-191 部署门禁 shader-replace 旧集缺口已修（pre 加校验）；T-186 落码 18837777（opt-in）DOING；T-189 DONE；总账 191 DONE137/DOING8/TODO21/BLOCKED18/CANCELLED6。
> **R-66 更新（2026-12-23 01:2x）**：T-187 远窗屏障 5635a9b8（LARP_WINDOW_BARRIER 默认 ON，Cache NONE；RDNA4 导数待 Cache FULL）、T-188(a) 堆切 c6331556（LARP_ALIAS_HEAP_MAX_MB 默认 OFF；ee57c4545b 待 Cache FULL）→ DOING；总账 191 DONE138/DOING11/TODO18/BLOCKED18/CANCELLED6（74.6%/77.6%）。
> **R-67 更新（2026-12-23 01:5x）**：T-185 发色表快照 f3acf9bc（LARP_HAIR_TABLES opt-in）与 T-138 cable 屏障 e32c68c4（LARP_CABLE_BARRIER opt-in）落码（Cache NONE，gpu lib 2824/1 预存 flake）；新 T-192（VODKA 85f93228d0 另项）；T-143/T-161 Cache FULL 留批；总账 192 DONE138/DOING13/TODO17/BLOCKED18/CANCELLED6（74.2%/77.7%）。
> **R-68 更新（2026-12-23 21:0x）**：B11 `A711453A` Cache FULL 批已发车 PID 22816（T-161 `7e9582df`、T-187b `d97cdef2`、T-193..T-197）；T-143/T-188b 规格 `_t143_spec.md`/`_t188b_spec.md`；VODKA 1009 条全量审计入账（T-198 + T-199..T-259；报告 `_vodka_review_slice1..6.md`）；Darner 余项 T-260/T-261；总账 261（54.5%/58.2%）。
> **R-69 更新（2026-12-23 22:1x）**：B11 首车 PID 22816 世界 35.0min 后 VOID-RING 新 RVA +0x85bac9（T-262 P2 DOING；单 bit 指针槽族；非 TDR/非 B11 变量）；同 B11 续车 PID 19332 21:54:40 入世界；总账 262（54.3%/58.2%）。
> **R-70 更新（2026-12-23 22:4x）**：B11 car2 host AV `XApuDequeueResult` 指针 bit35（同 T-148；car1 bit37 → 单 bit 指针族 T-263 P2 DOING；保留 B11）；watch 补 5 条 fault 签名；VODKA gap 284 条复核完毕（T-259/T-264 DONE；MISSING 102 → T-265..T-307 + T-308）；7 小件落码 T-227/233/241/249/250/251/253 DOING（仅 cargo check，测试延期）；总账 308（46.7%/51.3%）。
> **R-71 更新（2026-12-23 23:1x）**：T-183 上游续合 3f9b8d5c..27ca307b 54 提交 merge a23263e0；T-193..T-197 上游原提交同树；T-169 由上游 #722 取代；7 小件（T-227/233/241/249/250/251/253）延期单测补跑过；B12 3A7E0934 发车 PID 20536；未新增 T 行（总账 308）。
