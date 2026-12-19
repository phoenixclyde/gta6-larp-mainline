# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-19T18:19:17Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## skuza-oss/vodka — 37 new code commit(s) (first-sight)

- `da4549a766` 2026-12-19 05:07 [other] chore(release): release v0.8.1  _(files: apps/larp/Cargo.toml)_
- `7fc1ea06e3` 2026-12-19 03:59 [other] fix(subrender): preserve mirror filter weights across split lighting passes (#3543)  _(files: apps/larp/src/subrender.rs)_
- `1453762b68` 2026-12-19 03:40 [other] chore(release): release v0.8.0  _(files: apps/larp/Cargo.toml)_
- `65262d39b5` 2026-12-18 23:37 [other] chore(release): bump version to 0.8.0-rc.3 and update changelog  _(files: apps/larp/Cargo.toml)_
- `be442fa838` 2026-12-18 23:31 [gpu] perf(gpu): skip registry lock on untracked descriptor teardowns (#4088)  _(files: crates/larp-gpu/src/texevents.rs)_
- `d3491718be` 2026-12-18 23:20 [gpu] perf(gpu): add pipeline workers for a warm startup queue  _(files: crates/larp-gpu/src/pipeline/make.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `b86717595c` 2026-12-18 23:18 [gpu] perf(gpu): Reuse refresh scratch lists and hash shadow ranges without SipHash (#4270)  _(files: crates/larp-gpu/src/shadow.rs, crates/larp-gpu/src/watch.rs)_
- `b79e623fee` 2026-12-18 23:13 [gpu] Distinguish title and prebuilt RT compactions and report free space by placed heap kind  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/rt.rs)_
- `218c354300` 2026-12-18 23:13 [gpu] feat(gpu): opt in to missed frame-cap ticks on short waits  _(files: crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `68bff35d45` 2026-12-18 23:11 [gpu] perf(gpu): fix submission list reserve and clear diagnostics binds on drop  _(files: crates/larp-gpu/src/host.rs)_
- `a389ba2b79` 2026-12-18 23:10 [gpu] gpu: cache normalized texture layouts in bounded shards  _(files: crates/larp-gpu/src/resource.rs)_
- `043d17cb58` 2026-12-18 23:10 [gpu] gpu: distinguish queue and post-resume gaps in deferred traces  _(files: crates/larp-gpu/src/list/thin.rs, crates/larp-gpu/src/list/thin/trace.rs)_
- `d96453a325` 2026-12-18 23:10 [gpu] gpu: open recycled hosts without a second clear  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/list.rs)_
- `c21b51c3bb` 2026-12-18 23:08 [gpu] fix(gpu): keep shared pager slots out of reuse during storage writes  _(files: crates/larp-gpu/src/pager.rs)_
- `a39824e19a` 2026-12-18 23:02 [gpu] perf(gpu): track streamed mip completions with per-slice masks  _(files: crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/mips/allocation_tests.rs, crates/larp-gpu/src/mips/read_tests.rs, crates/larp-gpu/src/mips/volume_tests.rs)_
- `7971c019b5` 2026-12-18 23:01 [hle] perf(hle): read plain files directly into held mip buffers  _(files: crates/larp-hle/src/modules/dstorage.rs)_
- `3377e4e915` 2026-12-18 22:58 [gpu] perf(gpu): detile CPU-readable mip zero once per slice  _(files: crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/mips/cpu_mip_tests.rs)_
- `6c9ab454a4` 2026-12-18 22:50 [gpu] fix(gpu): clear observed XeSS frame generation when status query fails  _(files: crates/larp-gpu/src/xefg.rs)_
- `e58ef5a5a9` 2026-12-18 22:50 [gpu] Make frame generation readiness match what the launch and presents do  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/dlssfg/live.rs, crates/larp-gpu/src/xefg.rs, crates/larp-hle/src/settings/menu/framegen.rs …)_
- `b4e1bf85fd` 2026-12-18 22:50 [gpu] Show in F10 whether the selected frame generation can run  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/dlssfg/live.rs, crates/larp-gpu/src/streamline.rs, crates/larp-gpu/src/vendor.rs …)_
- `6ef33e42e0` 2026-12-18 22:39 [gpu] Improve translucent overlay readability and stabilize frame cap advice  _(files: crates/larp-gpu/src/overlay/advisor.rs, crates/larp-gpu/src/overlay/copy.rs, crates/larp-gpu/src/overlay/places.rs, crates/larp-overlay/src/canvas.rs …)_
- `28398694f6` 2026-12-18 22:30 [gpu] Keep the device removal reason last for launcher diagnostics  _(files: crates/larp-gpu/src/host.rs)_
- `03bb7da03c` 2026-12-18 22:30 [gpu] Keep concurrent GPU failures from cutting off DRED logging  _(files: crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/host.rs)_
- `166e067792` 2026-12-18 22:30 [gpu] fix(gpu): collect DRED once on generic device removal and frame generation fence loss  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/host.rs)_
- `1dae0e04b0` 2026-12-18 20:02 [other] chore(release): bump version to 0.8.0-rc.2 and update changelog  _(files: apps/larp/Cargo.toml)_
- `8824de09fb` 2026-12-18 19:59 [hle] dstorage: retry failed zlib reads without the Windows file cache  _(files: crates/larp-hle/src/modules/dstorage/inflate_cache.rs)_
- `0ed001f0bd` 2026-12-18 19:59 [gpu] gpu: flush pending barriers before recording indirect clamps  _(files: crates/larp-gpu/src/indirect.rs)_
- `678d3eda9f` 2026-12-18 19:59 [gpu] Blend translucent overlays and preview F9 position and F10 size live  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/blend.rs …)_
- `acfd47a14b` 2026-12-18 19:43 [gpu] gpu: centralize Wine recording policy and allow RTAS copy wait overrides  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/rt.rs, crates/larp-gpu/src/texevents.rs, crates/larp-gpu/src/vendor.rs)_
- `9010af4659` 2026-12-18 19:43 [gpu] gpu: prepare streamed views and synchronize RTAS copies under Wine  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `a2442c8908` 2026-12-18 19:40 [hle] Return map navigation to the keyboard on a new key press  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/menumouse.rs)_
- `f0f9529b63` 2026-12-18 19:40 [gpu] Serialize the Ray Reconstruction conversion root signature on the host  _(files: crates/larp-gpu/src/rr/convert.rs)_
- `9d732b4753` 2026-12-18 19:39 [gpu] Prefer the game window when creating the swap chain  _(files: crates/larp-gpu/src/host.rs)_
- `e4cf540288` 2026-12-18 19:39 [gpu] fix(gpu): Use filter reduction bits to identify comparison samplers for mip bias (#4160)  _(files: crates/larp-gpu/src/mip_bias.rs)_
- `8f400a64e1` 2026-12-18 19:39 [gpu] fix(gpu): Preserve unused descriptor ranges across bundle refills (#4007)  _(files: crates/larp-gpu/src/draw.rs)_
- `65c272daeb` 2026-12-18 19:39 [gpu] fix(gpu): Repair incomplete streamed textures on a complete 2D read (#4020)  _(files: crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/mips/allocation_tests.rs)_
- `9eaebdc8d4` 2026-12-18 19:39 [gpu] fix(gpu): Split oversized trail and scattering dispatches (#4224)  _(files: crates/larp-gpu/src/indirect.rs)_

## VGLALALA/vodka-rdna — 44 new code commit(s) (first-sight)

- `7ceb9af0d9` 2026-12-19 17:30 [core] Merge pull request #363: v1.5.0-pre.1  _(files: apps/larp/build.rs, apps/larp/src/guarded.rs, apps/larp/src/hooks.rs, apps/larp/src/main.rs …)_
- `827c316c9e` 2026-12-19 16:48 [other] Release v1.5.0-pre.1  _(files: crates/larp-overlay/src/perf/draw.rs, crates/larp-overlay/src/settings/draw.rs)_
- `cd7cf2d25d` 2026-12-19 09:45 [core] Merge sting/funny-darwin-b4zmu3 (overlay redesign, RT stability) into the launcher port  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/Cargo.toml, crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/cardmem.rs …)_
- `deeeb94f8b` 2026-12-19 09:43 [core] Merge branch 'sting/funny-darwin-b4zmu3' into worktree-agent-a634d52148cbdf454  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/Cargo.toml, crates/larp-gpu/src/cardmem.rs …)_
- `4501acc702` 2026-12-19 09:39 [gpu] Merge the VRAM leak fixes  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/heaps.rs …)_
- `adca502caa` 2026-12-19 09:38 [hle] Test F10's ray reconstruction row the way the redesigned menu steps it  _(files: crates/larp-hle/src/settings.rs)_
- `48db7fef26` 2026-12-19 09:38 [gpu] Order everything after ray-tracing structure builds, and position copies on NVIDIA under Wine  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/rt.rs)_
- `55445547bd` 2026-12-19 09:35 [gpu] Keep traces off acceleration structures built on lists not submitted yet  _(files: crates/larp-gpu/src/rt.rs)_
- `802c39c009` 2026-12-19 09:35 [gpu] Map streamed geometry in 2 MiB chunks and 8 MiB heaps on tight cards  _(files: crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/pieces.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `172d50e828` 2026-12-19 09:33 [other] Format the overlay's font script with Black  _(files: crates/larp-overlay/assets/make-fonts.py)_
- `09c65b1a0a` 2026-12-19 09:31 [gpu] Use 2 MiB ray tracing slabs on tight cards and keep compacted ones apart  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/rt.rs)_
- `1469ceceb2` 2026-12-19 09:30 [core] Merge branch 'sting/funny-darwin-b4zmu3' into worktree-agent-a956680d297658d8e  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcadence.rs, crates/larp-gpu/src/fgpacing.rs …)_
- `635c119270` 2026-12-19 09:30 [gpu] Name the structure copy stage around RTAS copies under Wine  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/rt.rs)_
- `2a0dd57113` 2026-12-19 09:30 [gpu] F10: group the neural rendering look rows; F9: XeSS's own multiplier  _(files: crates/larp-gpu/src/overlay/perf.rs, crates/larp-hle/src/settings/menu/catalog.rs)_
- `6cdaae5159` 2026-12-19 09:30 [core] Merge branch 'sting/funny-darwin-b4zmu3' into worktree-agent-af973ee9a60b9bcb5  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcadence.rs, crates/larp-gpu/src/fgpacing.rs …)_
- `2997a27a5a` 2026-12-19 09:30 [core] Merge the 120 FPS frame-rate cap and NIS sharpening  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcadence.rs, crates/larp-gpu/src/fgpacing.rs …)_
- `11a3d4bf6c` 2026-12-19 09:28 [core] Merge branch 'sting/funny-darwin-b4zmu3' into worktree-agent-a956680d297658d8e  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/frametimes.rs …)_
- `1364b1c26f` 2026-12-19 09:28 [gpu] Make depth plane twins at the first view of the depth plane  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/resource.rs)_
- `c9d44b9040` 2026-12-19 09:28 [core] Merge sting/funny-darwin-b4zmu3 (neural rendering look, XeSS 3x/4x) into the launcher port  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/capture.rs, crates/larp-gpu/src/dlssfg.rs …)_
- `bc305154b5` 2026-12-19 09:28 [core] Add NVIDIA NIS sharpening, keep HDR highlights in RCAS/CAS, free idle sharpening texture  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/nis/LICENSE.txt …)_
- `18569b68ae` 2026-12-19 09:28 [core] Merge pull request #364 from VGLALALA/sting/awesome-ride-irq9uc  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/xefg.rs …)_
- `e8b3277ff1` 2026-12-19 09:27 [gpu] Retire freed view slots in two phases, past the presents' queue  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/slotfree.rs, crates/larp-gpu/src/submitahead.rs)_
- `6297a159c3` 2026-12-19 09:26 [core] Merge XeSS frame generation 3x and 4x (VGLALALA/vodka-rdna#364)  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/frametimes.rs …)_
- `d65ad85b69` 2026-12-19 09:26 [gpu] Localize F9, the advisor's alerts and the shader progress into Chinese  _(files: crates/larp-gpu/src/overlay/advisor.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/pipeline/make.rs, crates/larp-hle/src/settings.rs …)_
- `bca3f5a0e2` 2026-12-19 09:26 [core] Merge branch 'sting/awesome-ride-irq9uc' of https://github.com/VGLALALA/vodka-rdna into sting/funny-darwin-b4zmu3  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/frametimes.rs …)_
- `6fb78989f1` 2026-12-19 09:26 [core] Neural rendering: style (Standard, Natural, Cinematic) and the look sliders  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/nr.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/zh.rs)_
- `02b78aee97` 2026-12-19 09:26 [gpu] Evict placed textures when the pager unmaps their memory  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/pager.rs …)_
- `502b252790` 2026-12-19 09:23 [gpu] Collect DRED once across concurrent GPU failures, the removal reason last  _(files: crates/larp-gpu/src/host.rs)_
- `fe6c86edcd` 2026-12-19 09:22 [core] Port upstream vodka 0.8's F9 and F10 overlays onto larp-overlay  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/Cargo.toml, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlssfg.rs …)_
- `56eaa08019` 2026-12-19 09:21 [gpu] Keep R11G11B10_FLOAT alias-pool members apart, charging only their bytes  _(files: crates/larp-gpu/src/poolheap.rs)_
- `be3622b58c` 2026-12-19 09:21 [core] Offer a 120 FPS frame-rate cap that holds against the title's 60 Hz requests  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcadence.rs, crates/larp-gpu/src/fgpacing.rs …)_
- `e57832c84d` 2026-12-19 09:19 [gpu] Bracket format-alias copies into the placed view with WAR and RAW barriers  _(files: crates/larp-gpu/src/texture.rs)_
- `10d6e2ae6e` 2026-12-19 09:18 [gpu] Keep shared pager slots out of reuse while a storage read writes them  _(files: crates/larp-gpu/src/pager.rs)_
- `4d81026eac` 2026-12-19 09:14 [gpu] Merge remote-tracking branch 'origin/main' into sting/awesome-ride-irq9uc  _(files: apps/larp/src/hooks.rs, crates/larp-gpu/src/frametimes.rs, crates/larp-gpu/src/lib.rs, crates/larp-hle/src/lib.rs …)_
- `1492dc22f3` 2026-12-19 09:11 [gpu] Merge pull request #352 from VGLALALA/sting/serene-pasteur-u4d7r0  _(files: apps/larp/src/hooks.rs, crates/larp-gpu/src/frametimes.rs, crates/larp-gpu/src/lib.rs, crates/larp-hle/src/lib.rs …)_
- `4dd7b07b67` 2026-12-19 09:10 [core] Merge the HDR picture controls, stick response, first-person FOV and Frame Warp reach  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/capture.rs, crates/larp-gpu/src/draw.rs …)_
- `9c2f9ed286` 2026-12-19 09:10 [core] Merge sting/funny-darwin-b4zmu3 (release 1.4.2) into the launcher port  _(files: apps/larp/build.rs, apps/larp/src/guarded.rs, apps/larp/src/hair.rs, apps/larp/src/hooks.rs …)_
- `ebb6bd3bc2` 2026-12-19 09:10 [core] Merge branch 'sting/funny-darwin-b4zmu3' into worktree-agent-a956680d297658d8e  _(files: apps/larp/build.rs, apps/larp/src/guarded.rs, apps/larp/src/hair.rs, apps/larp/src/hooks.rs …)_
- `c79f4e6c56` 2026-12-19 09:10 [core] Merge branch 'worktree-agent-a0cc0c999796d5b8f' into sting/funny-darwin-b4zmu3  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/capture.rs, crates/larp-gpu/src/draw.rs …)_
- `08c8d0488e` 2026-12-19 09:08 [shader] Port shader fixes from upstream vodka 0.8.x  _(files: apps/larp/build.rs, apps/larp/src/guarded.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/by_hash.rs …)_
- `2318304cfa` 2026-12-19 09:05 [hle] fix(settings): keep the Chinese frame generation help within two rows  _(files: crates/larp-hle/src/settings/zh.rs)_
- `645bdc4c02` 2026-12-19 09:05 [core] Port HDR picture controls, per-stick response, first-person FOV and Frame Warp reach from vodka v0.8.1  _(files: apps/larp/src/hooks.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/capture.rs, crates/larp-gpu/src/draw.rs …)_
- `3f0ab437ed` 2026-12-19 09:05 [hle] DualSense/DS4: a centred stick reads exactly 0  _(files: crates/larp-hle/src/modules/gameinput/playstation.rs)_
- `a757f2b9a4` 2026-12-19 08:56 [core] feat(xefg): XeSS frame generation 3x and 4x on AMD and NVIDIA cards  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/xefg.rs …)_

## recompdev/tequila — 25 new code commit(s) (first-sight)

- `0adef6b614` 2026-12-19 03:20 [gpu] 0.4.3: turn the job-system hooks off while ASI mods are loaded  _(files: apps/larp/src/mods.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `f1c2bf8c09` 2026-12-19 02:33 [hle] Clear the DLSS 5 session marker on a normal close  _(files: crates/larp-hle/src/modules/lifecycle.rs)_
- `0bda4d6d1a` 2026-12-19 02:08 [gpu] Tequila 0.4.3: heap ahead off by default, DLSS 5 runs with FG + MFG Unlocker, clean DLSS colour and motion vectors  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/dlss/sanitize.rs, crates/larp-gpu/src/heapahead.rs)_
- `e39ba54c36` 2026-12-19 00:46 [gpu] 0.4.2: draw no pixel for faint quad fades whose variant is not made  _(files: crates/larp-gpu/src/draw.rs)_
- `e3a51c1a04` 2026-12-19 00:26 [gpu] 0.4.2: fix NPC fade flicker, cap pipeline workers in the open world  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/make.rs)_
- `1df41fba64` 2026-12-18 22:25 [gpu] Draw the compact F9 view smaller  _(files: crates/larp-gpu/src/overlay/tequila_perf.rs)_
- `561be17422` 2026-12-18 22:06 [gpu] 0.4.1: restyle F9/F10 overlays and VRAM bar  _(files: crates/larp-gpu/src/overlay/tequila_perf.rs, crates/larp-gpu/src/overlay/tequila_ui.rs, crates/larp-gpu/src/overlay/theme.rs)_
- `2a8f2130f8` 2026-12-18 22:03 [other] 0.4.1: serialize global-table rewrites by default (one-frame A-pose)  _(files: apps/larp/src/hooks.rs)_
- `99b21a94ae` 2026-12-18 21:52 [gpu] 0.4.1: lighter pipeline loading, pressure retrim, opt-in pad speaker  _(files: crates/larp-gpu/src/drivercache.rs, crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/pipeline/make.rs, crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `8f49814f34` 2026-12-18 17:01 [gpu] fix(overlay): skip synchronous F10 redraws on busy-% drift and reset unsubmitted VRAM uploads  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/advisor.rs)_
- `531b151be4` 2026-12-18 16:49 [gpu] fix(dlss): combine title transparency mask (0x108) for DLSS SR/RR with barrier flush  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlss/mask_combine.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `d1ddaed761` 2026-12-18 16:49 [gpu] fix(indirect): flush pending enhanced barriers before indirect clamp dispatch  _(files: crates/larp-gpu/src/indirect.rs)_
- `f4227ff136` 2026-12-18 16:49 [gpu] fix(mips): stop crediting texheap holes as free VRAM below 15 GiB  _(files: crates/larp-gpu/src/mips.rs)_
- `2e288b6ab2` 2026-12-18 16:49 [gpu] fix(gpu): retire unverified 5630e9f88a7bf24d.pixel breakable glass replacement  _(files: crates/larp-gpu/src/retired_shaders.rs, crates/larp-gpu/src/shader_replace.rs)_
- `94cd1781a6` 2026-12-18 16:41 [gpu] fix(dlssfg): pause DLSS frame generation while the F10 settings menu is open  _(files: crates/larp-gpu/src/dlssfg.rs)_
- `072746ffcb` 2026-12-18 16:41 [gpu] feat(overlay): Tequila Glassmorphism F9 HUD and pipeline compilation progress card  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/canvas.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/overlay/tequila_perf.rs)_
- `f69369a474` 2026-12-18 15:59 [shader] perf(shader): add measured NVIDIA Wave32 native-f16 tune pairs  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/tune_table.rs)_
- `33d96071be` 2026-12-18 15:58 [gpu] perf(shadow): port LMB v0.7.0 lock-free 64 KiB radix page table for BUFFERS  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/shadow.rs, crates/larp-gpu/src/shadow/radix.rs)_
- `b96613af87` 2026-12-18 15:58 [gpu] fix(cardmem): add bounded OOM commit give-back with single retry  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/cardmem/commit.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/poolheap.rs …)_
- `1faec8bace` 2026-12-18 15:57 [gpu] fix(drivercache): trim mapped DXCache once after startup warming and tighten atomics  _(files: crates/larp-gpu/src/drivercache.rs)_
- `655ccc3fd8` 2026-12-18 15:57 [gpu] perf(overlay): fix F10 Tequila menu 4K FPS drop  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/canvas.rs, crates/larp-gpu/src/overlay/tequila_ui.rs)_
- `63fc14907f` 2026-12-18 10:32 [gpu] fix(settings,subrender): guard buggy untested shadow/VRS/tree options, clean PS5 Pro preset, and auto-unlock 8 CPU workers  _(files: apps/larp/src/subrender.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/settings.rs)_
- `59c45af262` 2026-12-18 08:11 [other] subrender: use 8 workers on 16+ logical CPUs and 5 below to avoid partial 6-worker RT BLAS drops  _(files: apps/larp/src/subrender.rs)_
- `f72bfc84be` 2026-12-18 07:08 [gpu] gpu(host): wire ownedslab::flush_zeros on submissions and update v0.4.0 docs  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/ownedslab.rs)_
- `5594c36b48` 2026-12-18 07:08 [gpu] gpu(ownedslab): complete VODKA v0.7.7 f6426ea 8 GB copy-slab parity  _(files: crates/larp-gpu/src/ownedslab.rs)_

## JaxeMaster/Jaxe — 18 new code commit(s) (first-sight)

- `6678f9bb28` 2026-12-19 17:07 [other] Merge pull request #345 from JaxeMaster/fix/draw-record-exhaustion  _(files: apps/jaxe/src/heap_events.rs, apps/jaxe/src/heap_events/records.rs, crates/jaxe-game/src/hooks.rs)_
- `8314f0430e` 2026-12-19 17:01 [other] fix(gpu): prevent null writes when the draw record pool fills  _(files: apps/jaxe/src/heap_events.rs, apps/jaxe/src/heap_events/records.rs, crates/jaxe-game/src/hooks.rs)_
- `89454e3ec5` 2026-12-19 16:38 [other] Merge pull request #343 from SovietBearz0r/fix/auto-tune-run-logs  _(files: tools/test_tune_logs.ps1)_
- `d3c331f926` 2026-12-19 16:32 [other] Stop Auto Tune when a run lacks gameplay readings  _(files: tools/test_tune_logs.ps1)_
- `47610a82e9` 2026-12-19 16:13 [other] jaxe v2026.12.18.19 (AMD)  _(files: apps/jaxe/src/advisor.rs, apps/jaxe/src/run.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/frame.rs …)_
- `b9e443b3f8` 2026-12-19 16:03 [other] jaxe v2026.12.18.18 (AMD)  _(files: tools/check_release_zip.py, tools/test_auto_tune.ps1, tools/test_launcher_compile.ps1, tools/test_launcher_packages.ps1 …)_
- `9b38aa30a8` 2026-12-19 12:18 [other] jaxe v2026.12.18.17 (AMD)  _(files: apps/jaxe/src/pieces.rs, apps/jaxe/src/run.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs …)_
- `0a353d4464` 2026-12-19 10:24 [other] jaxe v2026.12.18.16 (AMD)  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/phase_order.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `e47f7f98da` 2026-12-19 01:05 [other] jaxe v2026.12.18.15 (AMD)  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/heaps/copies.rs …)_
- `e2cca2a7df` 2026-12-19 00:35 [other] jaxe v2026.12.18.14 (AMD)  _(files: crates/jaxe-hle/src/modules/dstorage.rs, crates/jaxe-hle/src/modules/placement.rs, crates/jaxe-hle/src/modules/placement/topology.rs, tools/test_shader_workers.ps1)_
- `2db23e6283` 2026-12-19 00:27 [other] jaxe v2026.12.18.13 (AMD)  _(files: crates/jaxe-shader/src/emit/bitcode/opt.rs, crates/jaxe-shader/src/emit/bitcode/tree.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/src/emit/shader.rs …)_
- `b6d55ea60b` 2026-12-19 00:10 [other] jaxe v2026.12.18.12 (AMD)  _(files: crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/heaps/copies.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/hostmem.rs …)_
- `9ddae5018e` 2026-12-18 23:29 [other] jaxe v2026.12.18.11 (AMD)  _(files: tools/test-xefg.ps1, tools/test_amdnr_launcher.ps1)_
- `d5c345a75a` 2026-12-18 23:02 [other] jaxe v2026.12.18.10 (AMD)  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/bgidle.rs, crates/jaxe-gpu/src/corona.rs …)_
- `48454e9458` 2026-12-18 19:49 [other] jaxe v2026.12.18.8 (AMD)  _(files: crates/jaxe-hle/src/modules/dstorage/stats.rs, crates/jaxe-hle/src/settings.rs, crates/jaxe-shader/key-sources/v2026.12.18.7/emit/by_hash.rs.txt, crates/jaxe-shader/key-sources/v2026.12.18.7/lib.rs.txt …)_
- `46ec207d2d` 2026-12-18 07:04 [other] jaxe v2026.12.18.7 (AMD)  _(files: crates/jaxe-shader/src/emit/lower.rs, crates/jaxe-shader/src/emit/shader.rs)_
- `fc883cab7f` 2026-12-18 06:19 [other] jaxe v2026.12.18.6 (AMD)  _(files: apps/jaxe/src/heap_events.rs, crates/jaxe-game/Cargo.toml, crates/jaxe-game/src/hooks.rs, crates/jaxe-game/src/lib.rs …)_
- `0a46e4524b` 2026-12-18 04:20 [other] jaxe v2026.12.18.5 (AMD)  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-shader/src/emit/bitcode/opt.rs, crates/jaxe-shader/src/emit/by_hash/idle_lds_reads.rs …)_

## wizard369op/wizardslop — 1 new code commit(s) (first-sight)

- `5ec975fd09` 2026-12-19 01:55 [core] LARPSLOP 0.7.3  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/dlssfg/hybrid.hlsl, crates/larp-gpu/src/dlssfg/hybrid.rs …)_

## LadrilloEnBici/Allan — 5 new code commit(s) (first-sight)

- `b31fca6d32` 2026-12-17 02:19 [gpu] feat: Allan v60 — LMB v0.6.3 compiler & WDDM spill guard + Clancy v1.9.4 DLSS, shadow, RT & stability suite  _(files: apps/larp/src/gi_ultra.rs, apps/larp/src/heap_events.rs, apps/larp/src/main.rs, apps/larp/src/run.rs …)_
- `1a7f3cc4dd` 2026-12-17 00:26 [gpu] Allan v59: FP16 export clamp, quad/wave dedup, RT compaction inheritance, buffer-seq isolation, Reflex FG fix, 8GB DLSS-SR release, DXCache warm-map &  _(files: crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/draw.rs …)_
- `a1ad7038ca` 2026-12-16 23:44 [gpu] Allan v58: fix sky/volumetric flickering & RGB light/reflection NaNs  _(files: crates/larp-gpu/src/rt_throttle.rs, crates/larp-shader/src/emit/lower.rs)_
- `c26893fec8` 2026-12-16 23:16 [core] Allan v57: Retail SM 6.10 LinAlg (FP16+INT8), opt-in Neural Radiance Cache & Bestia 2/3 visual fixes  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/linalg.rs, crates/larp-gpu/src/neural_denoiser.rs, crates/larp-gpu/src/radiance_cascades.rs …)_
- `26e207533b` 2026-12-16 19:19 [core] Allan v55: Hybrid Zero-RT 2.0 (RC v2 + SSR + Contact Shadows), Bestia 1/2/3 profiles, DXIL Turbo & RR denoiser bypass  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/radiance_cascades.rs …)_

## fabionfsc/sixseven — 10 new code commit(s) (first-sight)

- `19993c9438` 2026-12-17 22:51 [gpu] Honor border sampling and mip limits and validate shader resource records  _(files: crates/larp-gpu/src/shader_replace.rs, crates/larp-shader/src/emit/buffer_tests.rs, crates/larp-shader/src/emit/lower.rs)_
- `04b2cc801c` 2026-12-17 22:51 [gpu] Synchronize readback snapshots and normalize placed buffer states  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/copyback/readbacks.rs, crates/larp-gpu/src/copyback/readbacks/tests.rs, crates/larp-gpu/src/heaps.rs …)_
- `c84a590ecc` 2026-12-17 22:51 [gpu] Flush pending capture rows on failed presents and fatal exits  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/host/frame_csv.rs)_
- `5b1a1ac471` 2026-12-17 22:46 [gpu] Reject removed fences before skipping queue dependencies or advancing retirement floors  _(files: crates/larp-gpu/src/host.rs)_
- `916678012f` 2026-12-17 22:43 [other] Prepare Preview 40 and document source contributions  _(files: apps/sixseven/Cargo.toml)_
- `edd7fdb1f0` 2026-12-17 22:43 [gpu] Keep diagnostic paths out of pipeline keys and validate launcher selections  _(files: crates/larp-gpu/src/pipeline/manifest.rs)_
- `71bc0067e6` 2026-12-17 22:43 [hle] Split and retry transient storage reads within a bounded budget  _(files: crates/larp-hle/src/modules/dstorage.rs)_
- `fb10fca1cb` 2026-12-17 22:43 [gpu] Bound compute dispatches and correct packed signatures, HDR and temporal history  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/planes.rs, crates/larp-shader/src/emit/container.rs)_
- `4c003a2998` 2026-12-17 22:43 [gpu] Coordinate VRAM reservations and recover interrupted texture reads  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/texevents.rs)_
- `77f384b55d` 2026-12-17 22:43 [gpu] Retire depth descriptors safely and verify GPU progress before reuse  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/list.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 1 new code commit(s) (first-sight)

- `67f740c639` 2026-12-17 20:04 [gpu] PANDİK v2.2: opt-in VRAM, RAM and ray tracing memory savings, per-feature logs  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/drivercache.rs, crates/larp-gpu/src/featlog.rs, crates/larp-gpu/src/frame.rs …)_

## apxllxz/Aetos — 11 new code commit(s) (first-sight)

- `6554881416` 2026-12-19 17:57 [gpu] Add experimental frame pacing and heavy pipeline admission  _(files: crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/host.rs, crates/larp-gpu/src/pipeline/make.rs …)_
- `1e85539c83` 2026-12-19 16:44 [gpu] release: Aetos 1.9.6 — Vodka shader safety and GPU stability ports  _(files: crates/larp-gpu/src/indirect.rs, crates/larp-gpu/src/pager.rs, crates/larp-gpu/src/resource.rs, crates/larp-shader/src/emit/bitcode/opt.rs …)_
- `ec08e337d7` 2026-12-17 22:32 [other] release: Aetos 1.9.5 safe shader defaults after GPU hang  _(files: tools/launcher.ps1)_
- `5c805b2414` 2026-12-17 20:02 [other] fix: leave native bit ops opt-in after shader GPU hang  _(files: tools/dist/bin/launch.ps1)_
- `81a3a1b333` 2026-12-17 20:02 [other] fix: disable experimental shader paths after GPU hang  _(files: tools/dist/bin/launch.ps1)_
- `86936dc9c1` 2026-12-17 19:35 [core] perf: enable vendor-neutral shader optimizations and accumulate runtime fixes  _(files: apps/larp/build.rs, apps/larp/src/advisor.rs, apps/larp/src/copyback.rs, apps/larp/src/heap_events.rs …)_
- `2aaaafe952` 2026-12-17 15:09 [gpu] perf: Aetos 1.9.4 — real hardware Async Compute queue (D3D12_COMMAND_LIST_TYPE_COMPUTE) & lightweight GPU pass breakdown  _(files: crates/larp-gpu/src/allocators.rs, crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/cardzones.rs, crates/larp-gpu/src/host.rs …)_
- `8a5304dd98` 2026-12-17 13:50 [gpu] perf: Aetos 1.9.3 — narrow per-resource buffer barriers, Read->Read drop, Fat LTO & X-Ray bottleneck telemetry  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/list.rs, crates/larp-gpu/src/overlay/perf.rs …)_
- `c6f97d9ad0` 2026-12-16 19:28 [gpu] fix: Aetos 1.9.2 — crisp 1:1 native F10 font, CPU % in both F9 HUDs & vibrant sharp hover glow in launcher  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/font.rs, crates/larp-gpu/src/overlay/perf.rs, tools/dist/launcher.cmd …)_
- `6bf299f420` 2026-12-16 19:18 [gpu] fix: Aetos 1.9.1 — dynamic winmm/gdiplus loading (fixes startup crash), crisp hover text & instant Achievements tab  _(files: crates/larp-gpu/src/overlay/icons.rs, crates/larp-hle/src/achievements.rs, tools/dist/launcher.cmd, tools/launcher.ps1)_
- `492d1148cc` 2026-12-16 19:06 [gpu] feat: Aetos 1.9 — VRAM overflow guard, 2-mode F9 HUD, Hydra Neo 3D overlays & launcher polish  _(files: apps/larp/src/main.rs, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/overlay.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| JaxeMaster/Jaxe | `6678f9bb28` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| VGLALALA/vodka-rdna | `7ceb9af0d9` |
| VictoryX-dev/Revive | `6372f99a46` |
| WERFESR/PANDIK-WERFESR-SHADDER | `67f740c639` |
| apxllxz/Aetos | `6554881416` |
| fabionfsc/sixseven | `14785f5e8f` |
| gabztoo/LumeGX-RDNA1 | `99732c053d` |
| larp-more-better/larp-more-better | `2f3d9c9ab3` |
| recompdev/tequila | `7c09631b53` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| skuza-oss/vodka | `da4549a766` |
| wizard369op/wizardslop | `5ec975fd09` |
| zortos293/XSEmu | `f042c38fe3` |
