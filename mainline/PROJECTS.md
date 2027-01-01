# GTA6（Xbox Series → Windows）项目全景清单

> Maintained for **phoenixclyde/gta6-larp-mainline**. This is the living directory that `mainline/TRACKING.md` and `mainline/BACKPORTS.md` refer to.
> **Last review: 2027-01-01 23:30 GMT+8（R-197 全量复核：主线 1295 提交 + 第三方 206 提交 + 新项目核实；详见 §8 与 `BACKPORTS.md` R-197 节）。** Next step: when `upstream-status.md` shows a new version, refresh the affected row and add anything worth backporting to `BACKPORTS.md`.
> 口径：只写核验到的；`451` = GitHub DMCA 封锁；`404` = 已删除/不存在；`待核实` = 只见二手来源；两套排名口径（媒体 Gamefa 系 vs PortWatch 社区分）分列，不要混用。
> 不收录游戏本体文件；本项目清单只做索引。

## 0. 我们自己的主线

| 名称 | 类型 | 链接 | 最新 | 状态 | 备注 |
|---|---|---|---|---|---|
| **gta6-larp-mainline**（本仓） | 主线（larpcity 派生） | `github.com/phoenixclyde/gta6-larp-mainline`（**public，12-19 21:06 起**，D-008） | base `6213361c` + 2 commits（AMD 默认 + `LARP_WINDOW_AT`） | 活跃（我们的） | 基线上游 `6213361c`（12-19 05:38Z）；见 `MAINLINE.md`、`mainline/BACKPORTS.md`、`mainline/TUNING-PLAN.md` |

## 1. 运行时 / 兼容层主线与分支

| # | 名称 | 类型 | 链接 | ★ | 最新版本 / 更新 | 状态 | 值得关注 / 可借鉴的点 |
|---|---|---|---|---|---|---|---|
| 1 | **VODKA**（skuza） | 主线（高性能独立 fork of larp） | https://github.com/skuza-oss/vodka ；镜像 https://git.gtahub.st/skuza/vodka | 14,435（forks 1,715；12-06 创建；HLSL；GPL-3.0） | **v0.8.1** 12-19 05:31:10Z（v0.8.0 12-19 04:17Z；v0.7.7 12-17） | 活跃（pushed 12-19 05:31Z） | 社区第一主线；v0.8.0 标题即 "Major CPU and VRAM gains, AMD RDNA 4 crash fixes"；DLSS 5 NR（openNR）opt-in；显存分级遥测（`card_mb`/`cardmem`）与 8 GB 预算护栏可直接借鉴 |
| 2 | **LarpCity** | 主线（自托管，源自 CNF 的 larp） | https://git.larpcity.xyz/larpcity/larp ；Releases https://git.larpcity.xyz/larpcity/larp/releases ；GitHub 备份 `github.com/larpcitybackup/larp`（README 所述） | 不显示 | main `6213361c` 12-19 05:38:33Z（#325 opt-in float fast paths）；**v1.4-rc.2**（pre-release）12-16 22:00:53Z，built from `d659cb9a8`，落后 main 95 commits；稳定版仍指向 **v1.3.1** | 活跃 | GitHub 原仓 `larpcity/larp` → **HTTP 451**（非 404）；`larpcitybackup/larp` → API 404。Radicle 镜像 `rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn`；Linux/Proton + Nix flake；`LARP_IEEE_MUL`/`LARP_NATIVE_F16`/`LARP_FAST_MED3` 等 opt-in 开关 |
| 3 | **larp-more-better（LMB）** | 主线级分支（基于 larp-frontier） | https://github.com/larp-more-better/larp-more-better （另有诊断 CLI 仓 `larpmorebetter/larp-more-better`，Go，MIT，★1） | **864**（forks 54；12-10 创建；Rust；GPL-3.0） | **v0.7.0-hotfix2** 12-18 10:43:42Z（pre-release，tag 与 experimental 共用 `v070-a` 着色器缓存）；最新稳定 tag **v0.6.3** 12-16 23:01Z | 活跃（pushed 12-18 10:43Z） | Fat-LTO + PGO 双架构（`larp.exe` x86-64-v3 + `larp-znver5.exe`）；"RT 池 -42%"；热修复走 drop-in zip 不重编着色器；`lmb.toml` + F10/F9 原生设置面板；Native Graphics 标签页 |
| 4 | **larp-frontier**（CuddlyBlanket） | 上游基底（LMB 的上游） | https://git.gtahub.st/cuddlyblanket/larp-frontier （GTA HUB 自托管；GitHub 未找到） | — | 未查到版本号 | 未知（LMB v0.6.3 发布说明称 "builds on larp-frontier"） | 只在 git.gtahub.st 上，需单独跟踪 |
| 5 | **VODKA-RDNA**（VGLALALA） | 分支（VODKA 的 AMD/RDNA 移植） | https://github.com/VGLALALA/vodka-rdna | 601（forks 68；12-11 创建；Rust） | **v1.5.0-pre.1** 12-19 17:55Z（PR #363：合 VODKA 0.8.x 启动器/overlay + weather/shader/memory/stability；translator 变更需重建缓存）；此前 v1.4.2 12-19 03:04Z | 活跃（pushed 12-19 09:56Z） | 修 "AMD 编译着色器崩" 的整套 AMD 分支；12 个替换着色器；自述仅 RX 7900 XTX 单卡验证（早期） |
| 6 | **Tequila**（recompdev） | 分支（VODKA 的"视觉一致性+稳定性" fork） | https://github.com/recompdev/tequila | 229（forks 8；12-11 创建） | **v0.4.3** 12-19 03:27:29Z（v0.4.2 仅早 2.5 小时） | 活跃（pushed 12-19 03:27Z） | Fat LTO x86-64-v3；README 明确 "built on skuza-oss/vodka + 选自 LMB 的修复"；自称面向 8–16 GB 显存与多核 CPU |
| 7 | **Darner**（原 VIctory-NVIDIA） | 主线（VIctory 系，改名后独立发布） | GitHub `https://github.com/tyr0nsur/Darner`（**HTTP 451**）；GTA HUB `https://git.gtahub.st/TrustNo1/Darner`（issue 区）；Codeberg `https://codeberg.org/Escarribur/Darner`；说明站 https://darner.app/ | ~2.1K（darner.app 12-15 标注） | 最新 tag **v2026.12.14.08**（darner.app 标注 12-15 00:40 UTC）；GTA HUB 主分支最后提交 `f37cfa5` 2026-12-18 18:07 -08:00（=12-19 02:07Z），1,586 commits；issue 区 227–228 open | 活跃（被 451，但 GTA HUB/Codeberg 持续更新） | 单一可执行 `darner.exe`（无安装器/服务）；F1 设置/F2 Advisor/F3 统计；`darner.exe get-d3d12` 自检 SM6.6；首次启动迁移旧 `victory` 存档；CodeFloe 渠道已 404 |
| 8 | **Jaxe**（JaxeMaster，维护者 MrEikka） | 分支（AMD Radeon RX 6000+ 专用层） | https://github.com/JaxeMaster/Jaxe ；镜像/下载 `https://git.gtahub.st/MrEikka/jaxe` | 72（pushed 12-19 10:24Z） | **v2026.12.19.1** 12-19 17:49Z（PR #345 draw-record pool null-write，pool 20k→40k）；此前 v2026.12.18.7 12-18 07:05Z | 活跃 | 版本切换+回滚的启动器；`jaxe.ini` 每安装独立；共享存档 `%LOCALAPPDATA%\jaxe\data`；自带 FasterMP(原 sixm) 多人组件；VODKA v0.7.7 贡献者名单里出现 `MrEikka`/`jaxe`（修复经 ByBogdy 流入 VODKA） |
| 9 | **ReVive（Project ReVIve，原 VictoryX）** | 分支（AMD 优先，原创重构） | https://github.com/VictoryX-dev/Revive | 未查到（API 额度用尽） | 每次 merge main 自动发 `dev-…` pre-release；稳定 `vX.Y.Z` 手动放；本轮未查到具体号 | 活跃 | 原生 `.msi` 安装器 + Web-UI 启动器（Tauri2）；F9/F10 HUD；发现"拷贝队列排在主机队列后"导致流式卡顿，默认改为无序（`VICTORYX_PIECES_COPY_UNORDERED`），A/B 平均帧 +8–12%；LZ4 打包 PSO 缓存 `VICBLOB2`；`IoRing` DirectStorage；RX 9070 XT 参考机 |
| 10 | **Foxhound** | 分支（VIctory 系，RTX 专用+DLSS 启动器） | `readmet3xt-lab/foxhound`（**451**，12-16 起）；DMCA 记录还点名 `sebbeeee/foxhound` 及 500+ forks | README 曾 ~2,480★ / 360 forks（foxhoundgta6.wiki） | **v0.8.2** 2026-11-30（最后公开版）；README 提到 0.8.3 测试构建 | 被封（451；12-05 曾 404，12-07 恢复，12-16 再 451） | 自带 Foxhound.exe 图形启动器（分辨率/DLSS 模式/FG/VRAM 限/30-40-60 帧目标）；RTX 4070 SUPER 1440p DLSS Q 中位 33.3 ms 自报 |
| 11 | **VIctory**（Marvisak） | 老祖宗主线 | `https://github.com/Marvisak/VIctory`（**451**） | 11-25 时 ~11.9k★ | 无 release；12-01 DMCA 潮被删 | 被封 | Rust、GPL-3.0；12 月几乎所有分支的代码源头 |
| 12 | **XCL** | 通用层（Xbox Series→Windows，非 GTA6 专用） | `xcl-dev/xcl`（**451**） | — | — | 被封 | XSEmu、ReVive 早期（<2026.12.06-r4）都用过它的 console-only CPU 指令模拟 |
| 13 | **XSEmu**（zortos293） | 独立运行时（XCL 分支，通用 Xbox GDK runner） | https://github.com/zortos293/XSEmu | **1,694** | pushed 12-19 07:48Z | 活跃 | 把 Xbox Series 着色器机器码→HLSL→DXIL；Series X/S 每游戏可选；GTA6 只到"进世界但无光照"，不是主打 |
| 14 | **ReVIctory** | 分支（AMD RDNA3/4 优先） | `ReTerryDavis/ReVIctory` → **12-15 Take-Two DMCA 下架页**（github/dmca 2026-12-15-take-two）；现存 fork：`remembering7896/ReVIctory-ZH`、`ilgusmanoff/ReVIctory-RU` | ZH 仓 ★7 | 上游末版 v0.6.0（12-05，togame.io）；**ZH 仓 v0.10.0-zh-build1 12-12 04:50Z**；RU 仓 pushed 12-18 06:40Z | 上游被封；中文/俄文 fork 活跃 | 单文件 `victory.exe` 解压 FidelityFX/Streamline；Tactical Slate 启动器 |
| 15 | **larp-amd**（iceboerg00） | 分支（larp 的 AMD 分支） | `iceboerg00/larp-amd`（451，gtapcport.org 12-16 记）；相关：`gabztoo/LumeGX-RDNA1`（★75，LumeGX 1.0.9-beta.1 12-18 18:55Z，RDNA1 RX 5700 XT）、`BluTiger/larp-amd-rdna1`（只读镜像 `my-git-mirrors/larp-amd-rdna1` ★2，pushed 12-19 05:23Z）、`tezzgod74/Larper-AMD`（★4）、`LarpingMafy/Larping-Mafy-Launcher`（★3，基于 larp 1.2.3+jaxe 思路，RX 9070 XT） | 见左 | 活跃（多个衍生 fork） | larp-amd 4.6 / 4.6.1 被 BedLarp、Larping-Mafy 等引用 |
| 16 | **xmem 系 / 其它小分支** | 分支 | `DekompileDisDih/larp-xmem`；`lobomfz/VIctory-xmem`；`JustNowaa/JustCity`；`ByBogdy/victory-bogdy`（451）；`atox07/GimmzyLARP-3.0-out-preload`（★4，12-08）；`wizard369op/wizardslop` LARPSLOP 0.7.3（★30，12-19 01:56Z）；`LadrilloEnBici/Allan`（★13，v62/v63 experimental 12-17）；`sanzaru-js/BedLarp`（★1，pushed 12-12 18:00Z，"larp-amd 4.6 tuned for RX 9000/RDNA4"，无 release）；`Bobby120120/VIctory-LowEnd`（★4，VODKA 0.6.0 基底+低端机补丁，12-15）；`stellarr-studio/kelvaroq`（3DM 帖提及，★未查） | 见左 | 大多活跃/迭代快 | 都是"周抛型"实验分支；`portwatch-vi.xyz` 把它们统一折算成 0–100% 进度分 |
| 17 | **Leonida** | 最早传播项目（已停滞） | `avivetech/Leonida`（★199；描述：ItsNotRexed/Leonida 11-24 下线后的续作） | 199 | pushed 2026-11-24（创建即停） | 停滞 | 只有历史意义 |
| 18 | **ScarlettPort** | 早期层 | `kensou/ScarlettPort`、`marrowthescientist/ScarlettPort`（均为 11-28 创建副本）；`xdxd123/ScarlettPort`（12-02，"Screw Take Two. I managed to save it"） | ★0–4 | 12-02 后无更新 | 停滞 | portwatch 仍有 0.5.7 的 RX 7800 XT 实测（RT关 24.8 / RT开 8.7 FPS） |
| 19 | **MiniXS** | 分支/启动器套件 | `Androtim/MiniXS-Launcher` → **API 404**（larppc.com 12-16 记 Offline）；portwatch-vi.xyz 仍列 "MiniXS Androtim/MiniXS" 第 3（88.7%） | — | — | 失联/未知 | 待查 |

---

## 2. 启动器 / 工具 / 配套

| 名称 | 类型 | 链接 | ★ | 最新版本/更新 | 状态 | 备注 |
|---|---|---|---|---|---|---|
| **Americas Launcher**（isaac-btw） | 启动器（多 runner 编排） | https://github.com/isaac-btw/AmericasLauncher | **3,526**（forks 312） | **v3.4.11** 12-18 22:42Z | 活跃（pushed 12-19 12:10Z） | 管 Vodka/Vodka-RDNA/LarpCity/Darner/Foxhound/ReVIctory/CNF/Gimmzzy/victory-bogdy 等；共享存档（Shared saves，PR #951）、Mods 页（ViceX、x3GPS、PandaMart…）、`--play <runner>` 命令行；GPL-3.0；大量条目作者为 Claude（commit 签名可见） |
| **VILauncher**（dazacode） | 启动器 | https://github.com/dazacode/vilauncher | 1,147（forks 113） | pushed 12-19 07:05Z | 活跃 | 通用"社区游戏项目"安装/更新/启动（非 GTA6 专用） |
| **RecompLauncher**（elripalda） | 启动器（通用 recomp 集合） | https://github.com/elripalda/RecompLauncher | 6,439 | pushed 12-19 11:52Z | 活跃 | 定位 "PC recomps, all in one place"；是否收录 GTA6 条目**未验证** |
| **SixM launcher**（PlaySixM） | 启动器 | https://github.com/PlaySixM/launcher | 339 | pushed 12-18 21:53Z | 活跃 | SixM 多人 mod 官方安装/更新器（MPL-2.0） |
| **Launcher do rafa**（RParagon） | 启动器（VIctory-NVIDIA 系更新器） | https://github.com/RParagon/Launcher-do-rafa | 811 | pushed 12-19 11:04Z | 活跃 | 葡语；保持 Victory NVIDIA 更新并备份 release，不含游戏文件 |
| **rockstche** | "引擎+启动器"（基于 Xbox Series 游戏副本） | https://github.com/rockstche/rockstche | 159 | pushed 12-19 03:33Z | 活跃 | 葡语；性质待细看 |
| **gta6-leimeng-launcher**（ACGN-leilei） | 启动器（中文） | https://github.com/ACGN-leilei/gta6-leimeng-launcher | 2 | pushed 12-15 00:09Z | 低速活跃 | "一层一套参数"、检查更新、存档/模组管理、中英双语，C# MIT |
| **ocaso**（Elgeryy1） | 启动器 | https://github.com/Elgeryy1/ocaso | 2 | pushed 12-16 20:58Z | 活跃 | LarpCity/VODKA/Darner/ReVIctory 一键安装 |
| **Paddock**（AismelMult） | 启动器（Win+Linux） | https://github.com/AismelMult/paddock | 1 | pushed 12-19 03:14Z | 活跃 | 桌面端 runner 启动器 |
| **gta6-save-manager**（derek114514） | 存档工具 | https://github.com/derek114514/gta6-save-manager | 0 | pushed 12-18 22:20Z | 活跃 | VODKA/LarpCity/Darner/XSEmu 存档备份/恢复/迁移 |
| **Save Garage**（NotHGM） | 存档编辑器（PS5 存档↔PC） | https://github.com/NotHGM/save-garage | 780（forks 116） | **v1.65.0** 12-18 19:17Z | 活跃 | Python GPL-3.0，走主机 Data Transfer，免越狱 |
| **gta6-save-to-anything**（Noamb15） | 存档迁移 | https://github.com/Noamb15/gta6-save-to-anything | 116 | pushed 12-17 23:10Z | 活跃 | PS5/Xbox(beta)/22 个 PC 模拟器之间迁移 |
| **VIceBench**（KelboLive） | 基准工具 | https://github.com/KelboLive/VIceBench | 0 | pushed 12-19 04:33Z | 活跃 | 面向各兼容层的脚本化可复现基准 |
| **darner-copy**（ajufeng） | 镜像同步 | https://github.com/ajufeng/darner-copy | 2 | pushed 12-19 02:17Z | 活跃 | "darner 库的副本，1 小时同步一次" |
| **Lucid**（Cryptorial0） | Linux 启动器 | https://github.com/Cryptorial0/Lucid | 0 | pushed 12-19 11:01Z | 新 | 一个 Linux 启动器管 LARP/LARP-AMD/VODKA/Kovak/PengVIn |

（另有大量刚创建 1–2 天的：`nodesire7/gta6-launcher`、`long-bili/Laolong-GTALauncher`、`JRBleez/hotwire`、`fgvur25-creator/bpag-launcher`、`forwardvday/Launcher`、`cadfan/darner-setup`、`DKSus17/Suspect` 等，未逐一深查。）

---

## 3. MOD / 训练器 / 模组生态（代表性）

| 名称 | 类型 | 链接 | ★ | 最新版本/更新 | 状态 | 备注 |
|---|---|---|---|---|---|---|
| **Kerosene**（ACDevkit） | Mod 菜单/训练器 | https://github.com/ACDevkit/Kerosene | 790（forks 97） | **v0.14.0-alpha** 12-19 08:21:57Z（v0.13.5-alpha 12-18 12:02Z） | 活跃 | C++ MIT，构建在 ViceHook 之上；版本号带 alpha 但 GitHub 标为非 prerelease |
| **ViceHook**（0x000NULL） | 脚本钩子/.asi 加载器/训练器 | https://github.com/0x000NULL/vicehook | 129（forks 27） | **v0.19.0** 12-19 03:55Z（v0.18.0 12-18 22:31Z） | 活跃 | Kerosene 等大量菜单的底座（MIT） |
| **VISE（VI Script Extender）**（letilav0） | Mod 框架 | https://github.com/letilav0/VISE | 356（forks 61） | pushed 12-19 06:24Z | 活跃 | `.asi` + Luau；`xinput1_4.dll`/`vise_core.dll` 加载链 + 运行时 VFS + 游戏内控制台 |
| **VIper Framework**（viper-community） | 通用加载器 + 训练器 + Rust SDK | https://github.com/viper-community/viper （另有 `viper-mod-manager`） | 62（forks 16） | **v0.3.12** 12-15 23:56Z（17 assets） | 活跃（pushed 12-17 00:09Z） | GPL-3.0；自称 "216+ verified mods" 的 mod manager + 游戏内 F4 训练器 |
| **M0 Mod Menu**（AntiDajjal） | 通用训练器 | https://github.com/AntiDajjal/m0-mod-menu | 52（forks 5） | **v2.0.12** 12-18 17:23Z | 活跃 | 宣称支持 Victory/Foxhunter/Darner/Vodka/Larp/Clancy 等所有 PC port |
| **ReVIved-MP** | 多人 mod（自建服务器） | https://github.com/ReVIvedMP/ReVIved-MP | 81 | pushed 12-18 17:56Z | 活跃 | 玩家自托管 dedicated server |
| **protagonist-swap-mod**（Sweet-Victory） | 模组 | https://github.com/Sweet-Victory/protagonist-swap-mod | 176 | pushed 12-19 05:19Z | 活跃 | 单文件替换主角为配角，适配 Darner 与 CNF |
| **gta6master-vodka**（dliedke） | 训练器（Lua 5.4 脚本） | https://github.com/dliedke/gta6master-vodka | 71 | pushed 12-19 02:14Z | 活跃 | Windows x64 |
| **Riptide**（Dev-gu） | Mod 菜单 | https://github.com/Dev-gu/Riptide | 8 | pushed 12-18 23:02Z | 活跃 | LARP + darner；Builder Mode / spawner 实时预览 |
| **ViceX**（DracoZs） | 训练器（仅源码） | https://github.com/DracoZs/ViceX | 4 | pushed 12-18 18:59Z | 活跃 | VODKA/LarpCity/darner |
| **VINCO**（BattleOnTheRock） | Mod 菜单 | https://github.com/BattleOnTheRock/VINCO | 5 | pushed 12-18 21:57Z | 活跃 | ViceHook 风格的键鼠菜单 |
| **two-car-garages**（DarthPotato） | 玩法 mod | https://github.com/DarthPotato/two-car-garages | 0 | pushed 12-19 03:39Z | 活跃 | 把 11 个单车位车库改成双车位（Lua/MIT） |

**生态规模（GitHub 搜索 total_count，12-19 12:08–12:12 UTC 未认证搜索，仅供参考/会随查询词抖动）**：`larp gta` 161 个仓库；`larp gta6` 74；`gta6 vodka` 88；`gta6 trainer` 42；`darner gta6` 17；`gta6 runner` 14；`gta6 launcher` 2,291（关键词噪声大）。趋势：12-18~19 仍每小时有新仓库（`pushed 2026-12-19T11:xx` 的 GTA6 mod 仓大量出现），中文 Mod（Better Radio、Tifa 角色替换、gta6-arms-dealer-mod、VR mod 等）明显增多。

---

## 4. 信息 / 追踪站

| 站点/账号 | 类型 | 链接 | 最新状态（抓取于 12-19） | 排名/内容（原文数字） |
|---|---|---|---|---|
| **PortWatch VI（社区满分榜）** | 追踪站：社区实测 0–100% 进度分 | https://portwatch-vi.xyz/ | 页面有 **Dec 13** 变动记录；广告位显示 Overall progress 93.8% | **vodka 93.8%**（33.1 fps, 8 GB VRAM/11 GB RAM, 3,190 次测试）→ **LarpCity 90.5%**（29.1 fps）→ **MiniXS 88.7%**（24.9 fps）→ **larp-amd 88.2%** → **larp-xmem 87.2%** → **ReVive 86.8%**（25.1 fps）→ **Gimmzy 85.2%** → **victory-bogdy 84.8%** → **VIctory-xmem 83%** → **JustCity 81.2%**；口径：1440p 上采样到 4K、不开帧生成 |
| **PortWatch VI（.com，编辑榜/数据）** | 追踪站：编辑精选 + 实测库 + 新闻日志 | https://portwatchvi.com/ ；源仓 https://github.com/4lwayz/portwatch-vi | 榜单标注 12 月 17 日更新（页面年份写作 2025，按上下文应为 2026 笔误）；另一页 `portwatch-vi.xyz` | **Best builds now（12-17）**：01 **LarpCity 1.3.1**（12-17；RTX 5070 基础 26.0–28.4 FPS）→ 02 **Vodka 0.7.7**（12-17；RTX 3070 长帧 ≥50ms 由 135 降至 10）→ 03 **Darner v2026.12.13.02**（12-13；RTX 20/30）；**Furthest progress**：Foxhound v0.8.2 故事 8%（12-01）居首；53 GPU/185 记录；透明说明"25 项评估由 Claude 完成 + 5 项人工复核" |
| **DSOGaming / Wccftech / VGTimes / 网易·快科技（转述）** | 媒体评测（不定期，非持续榜） | https://www.dsogaming.com/videotrailer-news/gta-6-now-runs-better-on-high-end-pcs-than-on-ps5-pro-and-xbox-series-x ；https://wccftech.com/grand-theft-auto-vi-unofficial-vodka-pc-port-20-performance-rtx-5080-ray-tracing/ ；https://zh.vgtimes.com/gaming-news/177839-… ；https://www.163.com/dy/article/LE79BH4O0511CPVM.html | DSOGaming：10 天内排名洗牌；MxBenchmarkPC RTX 5080 4K/1440p：VODKA 比 LarpCity 更优；快科技 12-15 转述 | **DSOGaming：VODKA 第 1（高端卡不靠帧生成 >40 FPS，首个原生帧率超 PS5 Pro / XSX）→ LarpCity 第 2（29–30 FPS）→ … ReVive 第 6、VIctory 第 8、Gimmzy 第 10；12-04 时 Darner 才是第一**。VODKA v0.7.0 起支持 Ray Reconstruction；RT 噪点仍是主要画面问题 |
| **GameGPU** | 评测站（有持续的单项目新闻） | https://en.gamegpu.com/ （例：LARP CNF Build 1.3.0 1080p 2×FG 55–69 FPS，12-10；CNF 新构建 4K VRAM 6.1/6.6 GB，RTX 3070） | 12 月上旬多篇 | 提供了 CNF build 与 larp-amd 的低端卡数据点（GTX 1660 6GB 27–38 FPS） |
| **gta6wiki.wiki** | 通用 GTA6 wiki（非移植追踪站） | https://gta6wiki.wiki/zh/blog/gta-6-pc-port （2026-12-09） | 首页 12-19 仍在更新任务/收集攻略 | 12-09 的"移植全解析"是**引擎线索来源**：列出 Leonida/NotRexed、VIctory、Victory-NVIDIA→Darner、XCL、ScarlettPort、LARP、CNF、larp-amd、Foxhound、Americas Launcher/RecompLauncher、LarpCity、Gimzzy 各名字与状态；注明 11-24 约 3,007 仓、12-01 累计约 7,800 仓被下架 |
| **darner.app** | 单项目指南站（Darner） | https://darner.app/ ，/github/ ，/issues/ ，/releases/ | 数据核对 12-15；issue 摘要核对 12-19（330 条记录/227 open） | 记录 Darner 迁站链：GitHub `tyr0nsur/Darner`（release/星）→ GTA HUB `TrustNo1/Darner`（issue/当前 release）→ Codeberg `Escarribur/Darner`（源码镜像）；CodeFloe 12 月已 404 |
| **foxhoundgta6.wiki / gtapcport.org / larppc.com / gta6.isgame.org** | 单项/SEO 指南站 | 见来源清单 | 12-16~12-18 更新 | 内容详尽但多为二手/可能 AI 生成（isgame.org 有事实错位），只作线索、不作定论 |
| **cnflarp.app** | 原 CNF Larp 站 | https://cnflarp.app/ | 12-19 抓取时 **302 跳到广告域 `2osb.com/sftouch…`** | 判定：域名已过期/被停放或接管，**不要访问**；无可用信息 |
| **GitHub 上的小型追踪仓** | 追踪/索引 | `hammadxcm/gta6-pc-tracker`、`bc160201983/gta6-pc-port-tracker`、`kingzzim7-create/gta6--port-tracker-live-`、`jeffery-zhang/gta6-pc-runners-safety-index`、`ShyOffline/portwatch-vi-plus`、`SuperPlasmaPanda/Leonida-Test-Lab`（★15）、`luannzin/port-gellhorn`（★27，小 PC 实测笔记） | 多为 11-24~12-17 创建，更新慢 | 仅存档价值 |
| **社区** | 聊天/公告 | LarpCity Fluxer：`https://fluxer.gg/AIsq2bg7`；VODKA Fluxer：`https://fluxer.gg/KWtkSeP9`；Darner Discord `discord.gg/P767J8X5Qd` / Fluxer `fluxer.com/invite/tvbi7U5D`；Tequila Fluxer `fluxer.gg/bRXXJq3X`；vodka-rdna Discord/QQ 群 1137057759；ReVive Fluxer `fluxer.gg/yTRJDFQ7` + Telegram `t.me/victoryx_updates` | 来自各 README | 社区已从 Discord 大量迁往 Fluxer（Decrypt 报道） |

---

## 5. 线索待查

1. **`larp-frontier`**：只有 `git.gtahub.st/cuddlyblanket/larp-frontier`（来自 LMB v0.6.3 发布说明），GitHub 搜索无果；版本与活跃度未核实。
2. **MiniXS**：portwatch-vi.xyz 排名第 3（88.7%）写的是 `Androtim/MiniXS`；`Androtim/MiniXS-Launcher` API 404。其运行时代码仓/现状未知。
3. **`cnflarp.app`**：已跳转广告站，无法确认是否曾为官方 CNF 站。
4. **CNF 其人/其仓**：gta6wiki（12-09）称"没有媒体披露 CNF 是谁"；CNF-Larp 的 GitHub 入口只有被 451 的 `larpcity/larp` 及自托管 `git.larpcity.xyz`，CNF 原始仓（stock-original `1c2a608`）未见独立地址。
5. **`larpcitybackup/larp`**：LarpCity README/AGENTS.md 把它写成 GitHub 发布备份入口，但 API 返回 404；可能被封、改名或尚未创建。
6. **Jaxe 的直接上游**：README 只写 "a modified version of GPL-3.0 code"，未点名是 larp / larp-amd / VODKA 哪一支；VODKA 发布说明把 `MrEikka`/`jaxe` 列为贡献者。需要看其 LICENSE/NOTICE 才能确认代码血缘。
7. **`RecompLauncher`（★6,439）与 GTA6 的关系**：定位是通用 PC recomp 启动器，gta6wiki 把它与 Americas Launcher 并称，但未验证其是否真收录 GTA6 runner。
8. **`Gimmzy`**：只找到第三方 preload 仓 `atox07/GimmzyLARP-3.0-out-preload`（12-08）和 AmericasLauncher 的 `cnf-gimzzy` runner 选项；官方仓未找到。
9. **`Xbox2Windows`**：只在 11 月下旬旧追踪仓（`kingzzim7-create/gta6--port-tracker-live-`）描述里出现，无独立仓库被找到。
10. **`kelvaroq` / `VItoriaBr` / `gta6-victory-rtx3060` / `ztrx` / `hyphennn`**：只出现在 3DM 论坛帖、旧追踪仓、portwatch 文案里；本次未逐个核实仓是否仍在线。
11. **`ReVive` 星数/版本号**：GitHub 核心 API 额度耗尽（60/h，剩余 2，12:59 UTC 重置），未取到 `VictoryX-dev/Revive` 的 stars 与最新 tag；只通过页面确认活跃与功能。
12. **`/repos/tyr0nsur/Darner`、`readmet3xt-lab/foxhound`、`xcl-dev/xcl`、`Marvisak/VIctory`、`ByBogdy/victory-bogdy`、`larpcity/larp`** 均返回 451，无法读取 stars/releases，只能靠第三方页面（darner.app、foxhoundgta6.wiki、gtapcport.org）交叉印证。
13. `portwatchvi.com` 的页面年份出现 "2025 年 12 月 17 日"，与全部上下文（2026）矛盾，按抓取异常处理。
14. **ScarlettPort 是否仍维护**（最后看到的活动 12-02）；**VIctory-LowEnd** 等小分支的后续版本未逐日跟踪。

---

## 6. 来源清单（URL + 抓取/发布/提交日期）

GitHub API（2026-12-19 12:07–12:12 UTC 查询）：
- `GET /repos/{skuza-oss/vodka, VGLALALA/vodka-rdna, recompdev/tequila, larp-more-better/larp-more-better, larpmorebetter/larp-more-better, sanzaru-js/BedLarp, remembering7896/ReVIctory-ZH, ACDevkit/Kerosene, Dev-gu/Riptide, DracoZs/ViceX, DarthPotato/two-car-garages, ACGN-leilei/gta6-leimeng-launcher, 0x000NULL/vicehook, viper-community/viper, NotHGM/save-garage, AntiDajjal/m0-mod-menu, isaac-btw/AmericasLauncher, letilav0/VISE, dazacode/vilauncher, tyr0nsur/Darner, larpcity/larp, larpcitybackup/larp, Marvisak/VIctory, readmet3xt-lab/foxhound, xcl-dev/xcl, Androtim/MiniXS-Launcher, ByBogdy/victory-bogdy}` → 200/404/451 如正文
- `GET /repos/{...}/releases?per_page=3`：vodka v0.8.1 `2026-12-19T05:31:10Z`；vodka v0.8.0 `2026-12-19T04:17:15Z`；vodka-rdna v1.4.2 `2026-12-19T03:04:14Z`；tequila v0.4.3 `2026-12-19T03:27:29Z`；LMB v0.7.0-hotfix2 `2026-12-18T10:43:42Z`（prerelease）、v0.7.0-experimental `2026-12-18T06:01:27Z`；ReVIctory-ZH v0.10.0-zh-build1 `2026-12-12T04:50:24Z`；Kerosene v0.14.0-alpha `2026-12-19T08:21:57Z`；ViceHook v0.19.0 `2026-12-19T03:55:28Z`；VIper v0.3.12 `2026-12-15T23:56:22Z`；save-garage v1.65.0 `2026-12-18T19:17:16Z`；M0 v2.0.12 `2026-12-18T17:23:10Z`；LumeGX v1.0.9-beta.1 `2026-12-18T18:55:38Z`；wizardslop larpslop-0.7.3 `2026-12-19T01:56:16Z`；Allan v63.0.0-experimental.1 `2026-12-17T04:48:10Z`
- `GET /search/repositories`（sort=updated）："larp gta6"(74)、"larp gta"(161)、"darner gta6"(17)、"re-victory gta6"(1)、"gta6 vodka"(88)、"gta6 trainer"(42)、"larp-more-better"(12)、"darner"(404)、"gta6 compatibility layer"(26)、"gta6 runner"(14)、"Victory-NVIDIA"(265)、"ReVictory"(33)、"XSEmu"(13)、"larp-amd"(77)、"NotRexed"(16)、"larp-amd gta"(6)、"kelvaroq"(11)、"victory-fork gta6"(8) 等，12-19 12:08–12:24 UTC

网页：
- https://git.larpcity.xyz/larpcity/larp 及 `/releases`（抓取 12-19；main `6213361c` 12-19 05:38:33Z；v1.4-rc.2 12-16 22:00:53Z；v1.4-rc.1 12-14 05:22:51Z）
- https://darner.app/ 、/github/ 、（/install 内链）、- https://git.gtahub.st/TrustNo1/Darner （提交 `f37cfa5` 2026-12-18 18:07:01 -08:00）
- https://github.com/JaxeMaster/Jaxe 、/releases （v2026.12.18.7 12-18 07:05Z）
- https://github.com/VictoryX-dev/Revive
- https://github.com/larp-more-better/larp-more-better/releases （v0.7.0-hotfix2、v0.6.3 12-16 23:01）
- https://github.com/isaac-btw/AmericasLauncher/releases （v3.4.11 12-18 22:42:40Z）
- https://github.com/skuza-oss/vodka/releases （v0.8.0 "Major CPU and VRAM gains…"；v0.7.7 12-17 02:01；贡献者 `MrEikka`/`jaxe`、`ByBogdy`）
- https://raw.githubusercontent.com/{skuza-oss/vodka, VGLALALA/vodka-rdna, recompdev/tequila}/main/README.md
- https://github.com/ReTerryDavis/ReVIctory → "Repository unavailable due to DMCA takedown … 2026-12-15-take-two"
- https://portwatch-vi.xyz/ ；https://portwatchvi.com/
- https://www.dsogaming.com/videotrailer-news/gta-6-now-runs-better-on-high-end-pcs-than-on-ps5-pro-and-xbox-series-x （约 12-14/15）
- https://wccftech.com/grand-theft-auto-vi-unofficial-vodka-pc-port-20-performance-rtx-5080-ray-tracing/
- https://zh.vgtimes.com/gaming-news/177839-… ；https://www.163.com/dy/article/LE79BH4O0511CPVM.html （快科技 12-15）；https://www.163.com/dy/article/LE6Q7D960526D8LR.html （网易 Gamefa 盘点）
- https://gta6wiki.wiki/zh/blog/gta-6-pc-port （2026-12-09）；https://gta6wiki.wiki/ （首页 12-19）
- https://en.gamegpu.com/news/igry/larp-cnf-build-1-3-0-obespechil-do-69-fps-v-grand-theft-auto-vi-na-pk ；http://pt.gamegpu.com/news/igry/larp-cnf-build-1-3-0-… ；https://en.gamegpu.com/news/igry/larp-cnf-build-dlya-grand-theft-auto-vi-uspeshno-ulozhilsya-v-6-6-gb-videopamyati-v-4k
- https://gtapcport.org/foxhound-gta-6 ；https://foxhoundgta6.wiki/ （v0.8.2 2026-11-30；451 as of 12-16）；https://gtapcport.org/vodka-gta-6 （12-18 核对）；https://larppc.com/launchers
- https://newreleases.io/project/github/isaac-btw/AmericasLauncher/release/v1.0.1 ；https://rhino.decrypt.co/384250/… （12 月上旬 ReVIctory 报道）
- https://www.163.com/dy/article/LE47JBV50526D8LR.html （VODKA 0.5.0→0.6.1 连更）
- https://bbs.3dmgame.com/archiver/tid-6723676.html （3DM 论坛进度帖，列 fxceless/victory-fork、stellarr-studio/kelvaroq、uiliannn/VItoriaBr 等）
- https://github.com/msbx66/GTA6_Jaxe_Optimization_Package （jaxe v2026.12.04.3 优化包 README）；https://github.com/LarpingMafy/Larping-Mafy-Launcher README
- https://github.com/rockstche/rockstche （star/描述取自搜索 API）
- https://cnflarp.app/ → 302 至 `2osb.com/sftouch…`（广告跳转）

---

## 7. 方法说明

- **工具**：GitHub REST API 用 Python `urllib` 直连 `api.github.com`（未认证；核心 60/h、搜索 10/min，用完即止；`raw.githubusercontent.com` 不计额度用于读 README）；WebFetch 抓取 git.larpcity.xyz、darner.app、git.gtahub.st、GitHub releases 页、portwatchvi.com、portwatch-vi.xyz、gta6wiki.wiki 等；WebSearch（lite 模式）做媒体与站外交叉印证。git bash 的 `curl` 连 api.github.com 失败（SSL exit 35），故走 Python。
- **GitHub 搜索词**：`larp gta6`、`larp gta`、`darner gta6`、`darner`、`re-victory gta6`、`revictory gta6`、`gta6 vodka`、`gta6 launcher`、`gta6 trainer`、`larp-more-better`、`gta6 compatibility layer`、`gta6 runner`、`larp-amd`、`larp-amd gta`、`larp-amd-rdna`、`Victory-NVIDIA`、`ReVictory`、`foxhound gta`、`foxhound gta6`、`XSEmu gta`、`XSEmu`、`NotRexed`、`Leonida gta6 runner`、`XCL gta6`、`scarlettport`、`RecompLauncher`、`larp-frontier`、`ReVive gta6`、`gimmzy`、`victory gta6 fork in:name,description`、`Xbox2Windows gta6`、`jaxe`、`jaxe vodka`、`jaxe larp`、`Jaxe in:name`、`kelvaroq`、`victory-fork gta6`、`ztrx gta6`、`JustCity gta`、`larp-xmem`。
- **WebSearch 词**：`GTA VI PC compatibility layer ranking VODKA LarpCity December 2026`；`"Americas Launcher" GTA 6 PC compatibility layer github`；`GTA 6 "Foxhound" OR "XSEmu" OR "ReVive" OR "Gimmzy" OR "larp-frontier" compatibility layer 2026`；`"ReVive" GTA 6 PC port compatibility layer runtime github`；`jaxe vodka fork GTA 6 memory saving larp`；`dsogaming OR wccftech GTA 6 unofficial PC port LARP VODKA LarpCity performance December 2026`；`gamegpu GTA 6 CNF LARP тест производительности декабрь 2026`。
- **限制**：未认证 GitHub 核心 API 12:59 UTC 才重置，故部分 stars/tag 缺失（见"线索待查"）；451 仓库无法读 API，只能靠镜像站/第三方页互证；媒体排名（DSOGaming/Gamefa 体系）与 PortWatch 两套口径不同，已在表中分开标注，不要混用。

---

## 7. 维护规则（写给我们自己）

1. 新版本/新项目优先来自 `mainline/TRACKING.md` 的 watcher（`upstream-status.md`）与人工扫：`gta6wiki.wiki`（线索）、GitHub search（`gta6 larp` / `gta6 vodka` / `darner gta6` / `larp-more-better` / `gta6 compatibility layer`）、PortWatch（`portwatchvi.com`、`portwatch-vi.xyz`）、社区 Fluxer/Discord。
2. 每个条目至少：名称、类型、链接、★/版本/时间（能拿到多少写多少）、状态、对**我们主线**可借鉴的一点。
3. 被封（451）/下架的项目保留在表里并标注（历史 + 镜像线索）。
4. 每次 review 更新 "Last review" 行；不追求逐日精确，星数/版本以实时页面为准。
5. 发现可吸收的东西 → 进 `mainline/BACKPORTS.md`（带来源、目标文件、风险、单变量验证方式），不要只留在清单里。

---

## 勘误注记（2026-12-20，T-126 / D-030）

- **Darner**：官方为 GTA HUB `TrustNo1/Darner`（最新 v2026.12.18.02，GPL-3.0，VIctory 系）；`TrustNo1` 是维护者/GTA HUB 账号，不是分支名（分支为 main/base-next）。本树已有 mods 加载器与 `LARP_TRAINER=1`，仅跟踪。
- **CNF Larp**：不是独立分支；CNF 原件 `1c2a608` 存 `larpcity/larp` 的 stock-original（上游祖先）。"Series X/S 直启、原生键鼠、11 语言、内置 DLSS/FSR"属 LarpCity；`resolution=default` 只对旧构建成立（README:76 v4+ 已修）。市面带 CNF 名的启动器为第三方，拒入生产。
- **LarpCity**：正式版即上游本身（gamingwithhomie 维护）；内置 XeSS 不实（`docs/frame-generation.md:3` 明写不随包发 XeSS 二进制，仅 OptiScaler 路由）。测试版 v1.4-rc.2 的 139 PR/RR/native-16-bit/Streamline/约 370 MB/约 22 min 属实，本树基线 `08d3ea9956` 已含。
- **Kerosene**：`ACDevkit/Kerosene`（MIT，ViceHook 训练器，非移植层）；菜单热键 F4（larp 系/VODKA）、Darner 下 F6。
- **jaxe**：GPL-3.0 分支，官方仅 Radeon（RX 6000+）；"RX 7000 原生 FP16"未证实。

---

## 8. 2027-01-01 R-197 新增核实项目与发布刷新

> 核实方式：GitHub REST API / Releases / raw README 一手（2027-01-01），二手中介站只作线索。规则：GPL 兼容才可借鉴代码；无 LICENSE 不借鉴；`cnflarp.app` 已知跳广告不访问。

### 8.1 新项目（已加入 `mainline/sources.json` 提交观察）

| 项目 / 仓库 | 许可 | 星 / 活跃（01-01） | 最新版本与日期 | 值得关注 / 可借鉴之点 | 级别 |
|---|---|---|---|---|---|
| **Clancy** `https://github.com/ka1qux/clancy-larp` | GPL-3.0-or-later | ★696 / forks 55；pushed 01-01 | **v3.1.18** 2026-12-31 | v3.1.4 AMD RX 9000 (RDNA4) FSR Ray Regeneration（`CLANCY_FSR_RAY_REGEN=1`）；v3.1.9 Windows AMD Radeon RT 三守卫（空 TLAS 单不可达三角 `CLANCY_RT_EMPTY_TOP`、far-light gather 全屏障 `CLANCY_RT_GATHER_BARRIER`、RT 结构常驻映射防 tile unmap 后 `DEVICE_REMOVED` `CLANCY_RT_STAYS_MAPPED`）；v3.1.15 纹身/地面彩色块串行化与 RX 7000 电缆灯影串行化；issue #2292（RX 9070，驱动 **32.0.32031.5009** 同我们，车底/人脚夜间无影） | **core** |
| **Xiaohu** `https://github.com/larpxiaohu/xiaohu-launcher` | GPL-3.0 | ★186 / forks 12；pushed 01-01 | **v4.3.0** 2027-01-01（v4.2.4 12-31） | v4.2.4 "Crisp shadows"（默认关）；RX 9000 开 RT 停卡若干修复（作者无该卡未实测）；RT 关闭时不触碰 RT；"Dark shadows that flicker while driving: still open"；"Bright dots in mirrored lamps" 归 Ray Reconstruction；RX 9000 RT 减项后 RX 9070 XT 可玩 | **core** |
| **LMB-Smoove** `https://github.com/epsilon-a/LMB-Smoove` | GPL-3.0 | ★8；pushed 12-31 | **v1.0.4** 2026-12-31 | RT 太阳/灯影边缘平滑、栅栏阴影不再闪、许多灯不再穿墙/穿车；v1.0.4 修 RT 太阳影下海面暗方块（放弃 75m 外水面 RT 太阳影） | extended |
| **MagicNative-AMD** `https://github.com/bbb2/MagicNative-AMD` | GPL-3.0-or-later | ★0；pushed 12-31 | **v1.0.0** 2026-12-29 | Darner fork，RDNA2/3/4 自动分档；4 档 VRAM Governor；长会话 stale RT 撤离；消除 TEXTURE_BARRIER 后冗余 GLOBAL_BARRIER（约 2×）；AMD `one_queue`/`DIRECT_QUEUE_COMMON` | extended |
| **Larp-Aurora** `https://github.com/aiyou26/Larp-Aurora` | GPL-3.0 | ★5；pushed 12-30 | **v0.7** 2026-12-30 | 基于 LMB 0.8.1；`OpenRR` 实验默认关（RX 9000，需 FSR Quality、关 FG；**作者明言 RX 9070 XT 未验证**） | extended |
| **OpenRR** `https://github.com/OpenNeuralRendering/OpenRR` | GPL-3.0 | ★39；pushed 12-28 | v0.2.4 | RDNA3/3.5/4 的 DLSS Ray Reconstruction 去噪替代（D3D12/Vulkan） | extended |
| **Vodka Continued** `https://github.com/vodka-continued-pc-build/vodka-continued` | GPL-3.0 | ★11；pushed 12-31 | release 12-31（README 自称 1.1.1；二手站 1.1.5/1.1.6 Beta 1 有出入） | 原 VODKA 停更后的接续，收 140 个社区 PR（diff 库）；仅 NVIDIA 单卡验证，AMD 未测 | extended |
| **Redline** `https://github.com/xSavunBeyHD/redline` | GPL-3.0-or-later | ★40；pushed 12-26 | **v0.5.0** 2026-12-26 | 基于 vodka-rdna+vodka；RX 6600 8GB 实测 AliasPool 1433→481 MB（**−66%**）、RT 池 692→314–439 MB、峰值 VRAM 8107→6458–6701 MB；v0.4.0 含 `52a86f2c41d1882b` sun shadow min-max mipmap 中心采样修复 | extended |

### 8.2 既有项目版本漂移（2026-12-21 → 2027-01-01）

- **主线 larpcity/larp**：v1.4.0（12-27）、v1.4.1（12-30，241 PR，"distant lighting loop kept the card busy until the driver stopped the game" #1674）、v1.4.2（12-30，XeSS 2x–6x）、v1.4.3（12-31，新增 `LARP_FINE_MIPS` / `LARP_RT_TREE_MESHES` / `LARP_ALIAS_LET_GO` / `LARP_JOB_WORKER_CAP`）；版本说明强调翻译器改动需全量重译。
- **tequila**：v1.0.0（12-30）、v1.1.0（12-31，AMD 灯影 compute barrier 修复 + `rt_local_shadows` 默认上限 Low + 帧噪声 8→64 帧 + 可见性堆死循环守卫）。
- **Jaxe**：v2026.12.30.1、v2026.12.31.1、v2027.01.01.1（"RX 9070 XT 上 RADV 可再启动"；若干光照/阴影程序读错数据；显存满时 FG 暂停恢复；卡丢失前写完存档）。
- **PANDIK**：v3.3 / v3.3.1（"Araba altı gölgesi karıncalanmasın"：缩渲染时 `light_probes` 降到 1/4 频率致车底阴影变宽颗粒，提高到全尺寸频率可治，RTX 3060 代价 1.5–4 ms）、v3.4（Mods 页/显存保纹理/读盘合并与 25 ms 熔断；**AMD/Intel 未测**）。
- **LMB** v0.9.1（NVIDIA DLSS/RR 向：车辆拖影 `LARP_GI_STEADY`、RR 室内白点 `LARP_RR_REFLECTION_CUT`）、**LumeGX** 1.0.17（RDNA1，丢卡/白屏/纹理回归）、**Aetos** 1.9.26（Native PC 集成）、**Revive** dev-140（AOT pack/coalescing，无 Classic 可搬修复）、**XSEmu** v0.7.12（runner 清单）。
- **Darner**：GTA HUB v2026.12.30.01，v2026.12.25.01 起删 Classic 仅 Native。

### 8.3 拒收 / 禁用

- 二手站线索但 GitHub 无对应运行时仓：Mandy、Suspect、Digamma、Kelvaroq、WingVIn（仅小 fork）。
- 关键词堆砌/疑似批量 SEO 仓：`codeknightrivet/GTA-6-KytyPS5-GTA6-GTAVI`、`mrspade85/portwatch`、`jm9924861-jpg/projectshades`、`Clementine5555/GTA-6-PC`。
- 无 LICENSE 不借鉴代码：`cgz12345/vodka-legacy`、`Anthropia-tool/amd-rdna4-packed-fp16-issue`（仅作 RDNA4 f16 编译器错值证据引用，对应上游 `b8fc3809`）。
- `cnflarp.app` 仍跳广告，不访问；`portwatch-vi.xyz` 榜单 JS 动态渲染，不可作依据。
