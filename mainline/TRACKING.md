# Tracking — what we watch and how it stays current

Maintained for `phoenixclyde/gta6-larp-mainline`. Last manual review: **2026-12-19 20:15 GMT+8**.

## Sources watched

| Source | What we read | Where | Why |
|---|---|---|---|
| **larpcity/larp** (upstream, self-hosted Gitea) | `main` commits, tags/releases | `https://git.larpcity.xyz/larpcity/larp` · API `https://git.larpcity.xyz/api/v1/repos/larpcity/larp` | our base; bugs/fixes/features (AMD, RT, FSR FG, shaders) |
| **skuza-oss/vodka** (GitHub) | releases, main commits, issues #2950 #4311 #3993 #4331 | `https://github.com/skuza-oss/vodka` | most active fork; 0.8.0 RDNA4 ray-query guard; issue workarounds |
| **VGLALALA/vodka-rdna** (GitHub) | releases, README | `https://github.com/VGLALALA/vodka-rdna` | AMD-only fixes: RDNA4 shader guard #349, FSR version option, XeFG 3x/4x |
| **recompdev/tequila** (GitHub) | releases, CHANGELOG | `https://github.com/recompdev/tequila` | CPU scheduling / pacing fixes (NVIDIA-leaning) |
| **sanzaru-js/BedLarp** (GitHub) | README / commits | `https://github.com/sanzaru-js/BedLarp` | RX 9000/RDNA4 tuned build (larp-amd 4.6): shader switches, FG async queue |
| **larp-more-better** (LMB) | releases | `github.com/larp-more-better/larp-more-better` (upstream `git.gtahub.st/cuddlyblanket/larp-frontier`) | visual-quality fixes reused by vodka-rdna 1.4.2 and VODKA 0.8.0; Fat-LTO/PGO ideas |
| **JaxeMaster/Jaxe** | releases, README | `github.com/JaxeMaster/Jaxe` | AMD RX 6000+ layer; fixes that flow into VODKA |
| **VictoryX-dev/Revive** | README, commits | `github.com/VictoryX-dev/Revive` | copy-queue reorder +8–12 % fps, PSO cache (`VICBLOB2`) |
| **zortos293/XSEmu** | releases | `github.com/zortos293/XSEmu` | generic Xbox GDK runner (watch only) |
| **larpcitybackup/larp** (GitHub mirror) | repo existence / releases | `https://github.com/larpcitybackup/larp` | backup mirror referenced by upstream README |
| **AMD release notes** | Adrenalin driver releases | `https://www.amd.com/en/resources/support-articles/release-notes/...` | driver fixes/known issues for RX 9070 XT / RDNA4 / FSR |
| Community trackers | rankings, new forks | `gta6wiki.wiki`（线索 wiki）, `portwatchvi.com` / `portwatch-vi.xyz`, `darner.app` | discovery of new projects (see `PROJECTS.md`). ⚠ `cnflarp.app` 12-19 已 302 跳广告域，不要访问 |

## Automated watcher

- `mainline/scripts/upstream_watch.py` (stdlib only) reads `mainline/sources.json`, queries the Gitea API and the GitHub API, and rewrites:
  - `mainline/upstream-status.json` (machine-readable snapshot)
  - `mainline/upstream-status.md` (human table + `CHANGED` list vs the previous snapshot)
- Runs daily via `.github/workflows/mainline-upstream-watch.yml` (cron `17 1 * * *` UTC = 09:17 GMT+8) and on demand (`workflow_dispatch`). It commits the refreshed snapshot when it changes.
- Run locally: `python mainline/scripts/upstream_watch.py` (optional `GITHUB_TOKEN` env for a higher GitHub rate limit).

## Third-party commit watch (commit-level; on demand + existing daily job)

- **Why**: our main job is porting good commits from the sibling projects (PROJECTS.md) onto our mainline — release snapshots miss fixes between releases, and VODKA moves fast.
- **Tool**: `mainline/scripts/thirdparty_watch.py` (stdlib). Tracks repos in `mainline/sources.json` with `"commits": true`: **core 7** = `skuza-oss/vodka`, `VGLALALA/vodka-rdna`, `recompdev/tequila`, `larp-more-better/larp-more-better`, `JaxeMaster/Jaxe`, `VictoryX-dev/Revive`, `sanzaru-js/BedLarp`; **extended 6** (discovered 2026-12-20, all GPL-3.0): `gabztoo/LumeGX-RDNA1`, `wizard369op/wizardslop`, `LadrilloEnBici/Allan`, `fabionfsc/sixseven`, `WERFESR/PANDIK-WERFESR-SHADDER`, `apxllxz/Aetos`. `zortos293/XSEmu` is release-only (`"commits": false`).
- **Output**: `mainline/thirdparty-commits.md` (new code commits since last run; filtered to `crates/ shaders/ apps/ tools/`, area = gpu/shader/hle/core; lists touched files) + `mainline/thirdparty-state.json` (last head per repo). First run with `--since <ISO>` lists history; afterwards only new commits.
- **Runs**: same existing daily `mainline-upstream-watch` workflow (right after `upstream_watch.py`; no extra scheduled job). Locally: `python mainline/scripts/thirdparty_watch.py` (set `GITHUB_TOKEN`/`GH_TOKEN` for the 5000/h rate limit; unauthenticated works at 60/h). **No scheduled new-project discovery** — add projects as they are found (PROJECTS.md / release notes / community / tracking).
- **Add a newly found project anytime**: `python mainline/scripts/thirdparty_watch.py --add owner/repo` (reads license/description, appends to `sources.json` with `commits: true`, and immediately first-sight scans it). Remove from commit watch: set `"commits": false`.
- **Triage rule**: digest → does our tree already have the equivalent? (grep/source read) → if not, add a `BACKPORTS.md` entry with source repo + SHA + target files + risk → one branch/commit + attribution + one single-variable test car. GPL-compatible only.
- **2026-12-20 first scan**: 13 commit-tracked repos, 152 code commits since 12-18 (124 core + 28 extended). Digest carried the untriaged list; top candidates listed in `BACKPORTS.md` "2026-12-20 初次提交级扫描".

## Manual review checklist (when a snapshot changes)

1. Read the new release notes / commits of the changed project (links in `PROJECTS.md`).
2. Is there a crash fix relevant to our fault classes?
   - GPU hang `0x887A0006` / `WATCHDOG 0x141` (RDNA4, ray-query, FG, copy-queue barrier)
   - title-side ring UAF `0xC0000005` (chain A `+0x27efbe/…+0x257035e ← +0x221c29c ← +0x2215eca`; chain B `+0x43c4591 ← +0x43c4314`)
   - `amdxc64.dll` compile crash / host `draw::State::bind` corruption
   - frame pacing / FSR FG / MVFG / FPS cap / VRAM / paging
3. Add/refresh the entry in `BACKPORTS.md` (value, source link, target files, risk, status).
4. If accepted: one branch/commit per backport, build, run a single-variable test car per `TUNING-PLAN.md`, record result in `BACKPORTS.md`.
5. Update `PROJECTS.md` (status/version/date) and the "Last manual review" line here.

## Version snapshot (manual, 2026-12-19 ~20:00 GMT+8)

| Project | Latest seen | Time (UTC) |
|---|---|---|
| larpcity/larp main | `6213361c` | 12-19 05:38 |
| larpcity/larp stable tag | v1.4-rc.2 | 12-16 22:00 |
| skuza-oss/vodka | v0.8.1 (runtime = 0.8.0; 0.8.1 launcher-only) | 12-19 05:31 |
| VGLALALA/vodka-rdna | v1.4.2 | 12-19 03:04 |
| recompdev/tequila | v0.4.3 | 12-19 03:27 |
| AMD Adrenalin | 26.12.1 WHQL (32.0.32031.5009) | 12-16 |

The live table is `mainline/upstream-status.md`.
