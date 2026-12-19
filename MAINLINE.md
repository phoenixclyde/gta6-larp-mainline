# gta6-larp-mainline

**Mainline fork of [larpcity/larp](https://git.larpcity.xyz/larpcity/larp)** (GPL-3.0-or-later) — the GTA6 (Xbox Series, title 1.0.2.1, image `b99f876b74d4a77f…`) Windows runtime.
Maintained by [phoenixclyde](https://github.com/phoenixclyde). No game files, code or assets are in this repository; you need your own copy of the game.

> **Status banner**: this is the project mainline (public since 2026-12-19 21:06; see `docs/DECISIONS.md` D-008 in the working copy). Upstream's GitHub repo was taken down on 2026-12-16 (Take-Two DMCA); the canonical upstream is self-hosted at `git.larpcity.xyz`. The repo was private until the owner explicitly chose to publish.

## What is in this mainline (pinned 2026-12-19)

Base: upstream `main` **`6213361c`** (2026-12-19 05:38:33Z, `perf(shader): opt-in float fast paths (#325)`), which already includes v1.4-rc.2 and every post-rc.2 fix (#2593 `LARP_COPY_ENHANCED_BARRIER`, #6475 shadow query helpers, #3624 FSR 2x pacing, #325/#336/#340/#323/#327 …).

On top, exactly **two local commits**:

1. `build(amd): carry AMD native-Windows defaults onto 6213361c` — the same switch content as upstream's AMD package commit `82da929b`: `WINDOWS_AMD_DEFAULTS = true` ⇒ on AMD under Windows `LARP_LOOP_EXIT`, `LARP_JOIN_EDGES`, `LARP_NO_LIVE_QUADS`, `LARP_HEAP_FIRST_LANE`; `LARP_COMPILER_GUARD` + pipeline worker cap 8. Upstream `main` keeps them **off** (`WINDOWS_AMD_DEFAULTS = false`); the official AMD zip is built with that commit.
2. `feat(hle): LARP_WINDOW_AT startup window placement` — `LARP_WINDOW_AT='x,y'` or `'x,y,w,h'` places the title window at startup (in `crates/larp-hle/src/modules/lifecycle.rs::fit`), so the game opens directly on the chosen monitor (here: third screen) instead of the primary one first. Unset = upstream behaviour.

### Local baseline build (not checked in)

| | |
|---|---|
| exe | 35,615,744 B · sha16 **`B57E32E42107D582`** · sha256 `B57E32E42107D582733A1DBE3A278614E98C8FD24688A0D74FAB4AF2B46B6D42` |
| built with | MSVC 14.44.35207 + UCRT/SDK 10.0.28000 (see `mainline/TUNING-PLAN.md`) |
| strings check | `LARP_WINDOW_AT` ✓ · `LARP_D3D12_DRED` ✓ · no probe hooks |
| test rig | i7-12700K (8P+4E/20T) · 64 GB · RX 9070 XT 16 GB (RDNA4) · Windows 11 · Adrenalin 32.0.32031.5009 (26.12.1 WHQL, measured 2026-12-20) |
| screens | BenQ EW3270U 3840x2160@60 (0,0) · DELL SE2423DS portrait 1440x2560@60 (3840,-411) · **JMGO 3840x2160@120 (5280,0)** |

## Read this first

- **`mainline/TUNING-PLAN.md`** — the full tuning plan for the test rig (stability first ≥30 base fps, then quality/fps), with exact settings, gates and rollback.
- **`mainline/PROJECTS.md`** — directory of GTA6 PC port / compatibility-layer projects (mainline + every other project found, with status and links). **This is the list to maintain.**
- **`mainline/TRACKING.md`** — what we watch, where, how often, and how the automated watcher works.
- **`mainline/BACKPORTS.md`** — the backport backlog: good ideas/收益 from VODKA, vodka-rdna, tequila, BedLarp, larp-more-better, jaxe, etc., with status and porting notes.
- **`mainline/upstream-status.md`** — latest machine-generated snapshot of upstream versions (refreshed by the `mainline-upstream-watch` workflow).

## Sync with upstream

```bash
git fetch origin main             # origin = https://git.larpcity.xyz/larpcity/larp.git
git rebase origin/main            # our two commits stay on top
# build, then run mainline/scripts/preflight.py before any play test
```

Upstream updates are watched daily by `.github/workflows/mainline-upstream-watch.yml` → `mainline/scripts/upstream_watch.py` (Gitea API for larpcity, GitHub API for the forks). When the snapshot changes, review `mainline/BACKPORTS.md` and decide whether a backport is worth a test car.

## Rules of the mainline

- **GPL-3.0-or-later** only. Backports only from GPL-compatible sources, with attribution in `mainline/BACKPORTS.md` and in the commit message.
- **No game files, no proprietary DLLs** (no Microsoft/AMD/NVIDIA runtime binaries, no dumps, no logs with personal data). Patches and source only.
- **One variable per test car**; every change measured against the tuning plan's gates (≥35 min in-world, ≥30 base fps, no `0x887A0006`/`0x141`/`amdxc64`).
- Keep `mainline/PROJECTS.md` and `mainline/BACKPORTS.md` current whenever the watcher reports a new release.

## Credits & license

GPL-3.0-or-later (see `LICENSE`). Upstream: **larpcity/larp** (self-hosted; formerly GitHub `larpcity/larp`, backed up by `larpcitybackup/larp`). Idea/backport sources are credited per entry in `mainline/BACKPORTS.md`: skuza-oss/vodka, VGLALALA/vodka-rdna, recompdev/tequila, sanzaru-js/BedLarp, larp-more-better, jaxe and others. Not affiliated with or endorsed by Rockstar Games / Take-Two Interactive.
