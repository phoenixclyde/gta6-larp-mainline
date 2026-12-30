# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-30T07:55:18Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 52 new code commit(s) (compare)

- `f49d444e80` 2026-12-28 22:55 [core] Merge pull request #155 from recompdev/release/v0.8.2-rc5  _(files: apps/larp/src/subrender.rs, crates/larp-game/Cargo.toml, crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/font.rs …)_
- `e5846d0d8c` 2026-12-28 23:46 [core] Fix PC key prompts for Tab, Caps, Ctrl and Alt  _(files: crates/larp-game/src/prompts.rs)_
- `d66c6b3af6` 2026-12-29 05:55 [core] Merge remote-tracking branch 'official-pr/293' into release/v0.8.3-rc1  _(files: crates/larp-game/src/prompts.rs)_
- `ace4659a84` 2026-12-29 06:03 [gpu] native: a read-only Mods page in the F10 menu  _(files: crates/larp-gpu/src/overlay/tequila_ui.rs)_
- `201e1874f9` 2026-12-29 07:20 [core] F10 Menu: left category rail, 11 Native / 9 Classic categories, and opt-in Game style  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/advisor.rs, crates/larp-gpu/src/overlay/panel.rs …)_
- `509ddd674b` 2026-12-29 07:34 [gpu] Multilang F9 & F10: English, Spanish, and Chinese (zh-CN/zh-TW) with live JSON overrides  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/canvas.rs, crates/larp-gpu/src/overlay/tequila_perf.rs, crates/larp-gpu/src/overlay/tequila_ui.rs)_
- `208d01ed05` 2026-12-29 10:29 [core] Merge pull request #156 from recompdev/release/v0.8.3-rc1  _(files: crates/larp-game/src/prompts.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/advisor.rs …)_
- `c446b5b511` 2026-12-29 10:34 [gpu] launcher, native: open the Tequila menu with a controller combination  _(files: crates/larp-gpu/src/pipeline/manifest.rs)_
- `c1d2eed701` 2026-12-29 10:36 [core] Prompts: apply Kole's updated Caps, Tab, Ctrl and Alt vector glyphs in Classic and Native  _(files: crates/larp-game/src/prompts/keys/art.rs)_
- `19913c573f` 2026-12-29 11:15 [gpu] Classic: cards under 7 GB keep more of the streaming target  _(files: crates/larp-gpu/src/pager.rs, crates/larp-hle/src/settings.rs)_
- `a538912ee4` 2026-12-29 11:15 [gpu] Classic: Beer RR's programs for water and glass are made before they are needed  _(files: crates/larp-gpu/src/rrraw.rs)_
- `c2b6e3bd00` 2026-12-29 11:15 [other] Classic: the camera keeps its field of view at 32:9 and 21:9  _(files: crates/larp-ultrawide/src/patches.rs)_
- `507d14a316` 2026-12-29 11:19 [core] Wire DLSS 5 nr_style and nr_preset into settings.ini, F1, F10, and Launcher  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-hle/src/settings.rs)_
- `e02fb5e4a1` 2026-12-29 11:22 [core] Merge feat/rc2-nr-style-and-tex-pacing: DLSS5 NR style/preset and look-behind texture pacing  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-hle/src/settings.rs)_
- `f95d06fc5c` 2026-12-29 11:52 [other] fix(subrender): 8 auto workers again on 16-23 threads when async compute is off  _(files: apps/larp/src/subrender.rs)_
- `6009975b36` 2026-12-29 11:53 [other] fix(subrender): also honor LARP_ASYNC_COMPUTE=0 for 8 auto workers on 16-23 threads  _(files: apps/larp/src/subrender.rs)_
- `cd09ffc182` 2026-12-29 13:11 [other] fix(mods): load mods that wait for the title image before it is mapped  _(files: apps/larp/src/mods.rs)_
- `fc524cf3ab` 2026-12-29 13:34 [core] Merge release/v0.8.3-rc2 into main  _(files: apps/larp/src/mods.rs, apps/larp/src/subrender.rs, crates/larp-game/src/prompts/keys/art.rs, crates/larp-game/src/settings.rs …)_
- `882d21a186` 2026-12-29 15:27 [gpu] Native and Classic: tight-VRAM (< 10 GiB) management and cold alias-pool reclamation  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/coldtargets.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/stream6.rs)_
- `42b06025d8` 2026-12-29 16:12 [shader] Native: keep material mask IGN dither and guard probe specular history under Max RT  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `359e19cb0a` 2026-12-29 16:13 [shader] Merge branch 'feat/rc3-max-rt-fix' into release/v0.8.3-rc3  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `0ba63e7641` 2026-12-29 16:31 [other] shader prep: cap displayed remaining ETA at 30 minutes  _(files: apps/larp/src/native/window.rs)_
- `1d23f3dcf9` 2026-12-29 17:33 [core] Offer the Neural Rendering resolution in 5% steps, as a slider  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/menu.rs)_
- `c324af148d` 2026-12-29 17:33 [core] Name three marks of the Neural Rendering resolution and make 70% the default  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/overlay/tequila_ui.rs, crates/larp-hle/src/settings.rs …)_
- `bc18114995` 2026-12-29 18:12 [hle] classic: add aircraft throttle and brake keys to the F10 menu  _(files: crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `bf3f51a305` 2026-12-29 19:24 [other] Native: opt-in finer DLSS hair using paired alternate shader forms  _(files: crates/larp-pack/src/lib.rs, crates/larp-pack/src/strands.rs)_
- `5ea756a61d` 2026-12-29 19:42 [gpu] Native and Classic: restore high ray-traced lamp and sun shadow settings  _(files: apps/larp/src/hair.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/menu.rs …)_
- `77e6d7414c` 2026-12-29 19:42 [shader] Classic and Native: preserve cutout detail and lane pairing in ray-traced sun shadows  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/whole.rs, shaders/native-replace/1250dc0656b3c091.compute.hlsl, shaders/native-replace/43ce3255529b200a.compute.hlsl …)_
- `87203799dd` 2026-12-29 20:32 [shader] Classic: stop far trees and water from flickering at dusk  _(files: shaders/replace/34fb51b8a0312e82.compute.hlsl)_
- `497c2db578` 2026-12-29 20:32 [shader] Shaders: keep power cables clean lines with upscalers  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/code.rs)_
- `9f9b78c0d5` 2026-12-29 20:42 [shader] Shaders: lower light-probe placement to an 8-cell loop for AMD  _(files: crates/larp-shader/src/emit/by_hash/code.rs, crates/larp-shader/tests/light_probes.rs)_
- `b9e20ef5bf` 2026-12-29 22:00 [core] Ultrawide: keep HUD, menus, films, scopes, and mini-games at 16:9 shape  _(files: apps/larp/Cargo.toml, apps/larp/src/heap_events.rs, apps/larp/src/main.rs, apps/larp/src/run.rs …)_
- `48fd7c19cd` 2026-12-29 22:00 [other] build(deps): update fast-bcpack to 0.2.1  _(files: crates/larp-formats/src/bcpack/parity.rs)_
- `bd20e1f384` 2026-12-29 22:00 [gpu] perf(formats): decode BC7 with fast-bcpack again  _(files: crates/larp-formats/src/bcpack.rs, crates/larp-formats/src/bcpack/avx2.rs, crates/larp-formats/src/bcpack/bc7_fast.rs, crates/larp-formats/src/bcpack/parity.rs …)_
- `e7e2c8842b` 2026-12-29 22:00 [hle] DualSense over Bluetooth: sleep for more of the wait between haptics reports  _(files: crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `3c5a62c1de` 2026-12-29 22:09 [other] Classic: notify title-watcher mods after hooks are placed  _(files: apps/larp/src/mods.rs, apps/larp/src/mods/title_watch.rs, apps/larp/src/run.rs)_
- `8e018ea068` 2026-12-29 22:20 [gpu] Ray Reconstruction: at least 32 jitter positions and no auto exposure  _(files: crates/larp-gpu/src/dlss.rs)_
- `984959b572` 2026-12-29 22:20 [shader] Native: LARP_STEADY_LEAVES=1 steadies leaves with Steady Indirect Light  _(files: apps/larp/src/native/prepare.rs, shaders/native/BUILD.md, shaders/native/build_all.py)_
- `609a98e824` 2026-12-29 22:20 [gpu] Keep the warm manifest across LARP_DS_BT_WAIT_OPT and refresh debug variables  _(files: crates/larp-gpu/src/pipeline/manifest.rs)_
- `a579ef164f` 2026-12-29 22:45 [core] HDR: port RenoDX.4 and fix Native LUT buffer bindings  _(files: crates/larp-game/src/reno4_rows.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/hdr.rs …)_
- `5f9fa97174` 2026-12-29 22:53 [hle] Fix cross-review findings for v0.9.0  _(files: crates/larp-hle/src/settings.rs, crates/larp-shader/src/emit/host.rs)_
- `cb9a56affc` 2026-12-29 22:53 [shader] Shaders: include rr_raw.rs in shader source list  _(files: crates/larp-shader/src/lib.rs)_
- `daab60cc57` 2026-12-29 22:54 [core] Add 3840x1200 (32:10) resolution preset  _(files: crates/larp-game/src/settings.rs, crates/larp-ultrawide/src/patches.rs)_
- `7b169bbf02` 2026-12-29 22:54 [core] Align Neural Rendering resolution parsing and naming across Classic, Native, and Launcher  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/overlay/panel.rs, crates/larp-hle/src/settings.rs)_
- `9b75b5c78c` 2026-12-29 23:19 [hle] Tests: include .ll shader sources and fix SETTINGS lookup in env_value test  _(files: crates/larp-hle/src/settings.rs, crates/larp-shader/tests/sources.rs)_
- `e488662319` 2026-12-29 23:23 [hle] Map: set markers where the cursor is in Classic and Native  _(files: apps/larp/src/run.rs, crates/larp-hle/src/lib.rs, crates/larp-hle/src/mapmark.rs, crates/larp-hle/src/mouselook.rs)_
- `4d18582105` 2026-12-29 23:23 [hle] Map: let button keys act where the mouse points in Classic and Native  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/menumouse.rs, crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `e0d0bac2e8` 2026-12-29 23:23 [other] Input: keep the title lock with TrueKeys so its pressure bar shows  _(files: apps/larp/src/hooks.rs)_
- `3997801dab` 2026-12-29 23:23 [gpu] Classic: skip two more tiled sun shadow shaders on RTX 50 drivers 616-620  _(files: crates/larp-gpu/src/shader_replace.rs)_
- `36f8d390c6` 2026-12-29 23:23 [core] Input: show right-stick keys instead of mouse on vehicle radio list  _(files: crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/hook.rs, crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `af14da5a23` 2026-12-30 00:18 [shader] perf(native): optimize 15 heavy compute, pixel, and volumetric shaders  _(files: shaders/native/0a5ecfee6b79e13b.compute.hlsl, shaders/native/36f04a4ed0ad1d9b.compute.hlsl, shaders/native/39f0e9aeb156a61c.compute.hlsl, shaders/native/48e74d16cbfa45e3.pixel.hlsl …)_
- `3a062c6d6d` 2026-12-30 01:07 [core] Input & Overlay: aircraft prompts, F9 non-turbo CPU, and F10 vibration controls  _(files: crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/hook.rs, crates/larp-game/src/prompts/keys.rs, crates/larp-gpu/src/overlay/perf.rs …)_

## JaxeMaster/Jaxe — 80 new code commit(s) (compare)

- `1bc71e0fb7` 2026-12-25 09:23 [other] perf(shader): bypass cube_direction for direct v_cube* sample coords  _(files: apps/jaxe/src/translate.rs, crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-shader/src/emit/bitcode.rs, crates/jaxe-shader/src/emit/lower.rs …)_
- `1ad36d9632` 2026-12-26 09:15 [other] perf(gpu): map geometry sparse tiles on copy queue and budget idle unmaps  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/sparse.rs)_
- `cd5bee16e3` 2026-12-26 09:15 [other] chore(gpu): log effective copy-queue tile routing and queue/unmap diagnostics  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/sparse.rs)_
- `5bd470cd09` 2026-12-26 12:06 [other] fix(shader): check producer types before bypassing cube reconstruction  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `3eaaac5b24` 2026-12-26 13:48 [other] Merge main into the cube sampling fix for integrated checks  _(files: crates/jaxe-formats/examples/texture_layout_bench.rs, crates/jaxe-formats/src/texture.rs, crates/jaxe-formats/src/texture/avx2.rs, crates/jaxe-gpu/src/work.rs)_
- `28425c567b` 2026-12-26 14:17 [other] fix(gpu): keep geometry mappings and piece writes on one queue  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-formats/examples/texture_layout_bench.rs …)_
- `128e4f0371` 2026-12-26 19:24 [other] feat: run on RADV under Windows  _(files: crates/jaxe-gpu/src/pipeline/blobs.rs, crates/jaxe-gpu/src/pipeline/compile.rs, crates/jaxe-gpu/src/pipeline/host/ret_b.rs, crates/jaxe-gpu/src/pipeline/make.rs …)_
- `0f90f40089` 2026-12-26 19:24 [other] fix(radv): stop the structure-build hang and present through DXGI  _(files: crates/jaxe-gpu/src/sparse.rs, tools/radv-windows/0003-loop-barrier-waits.patch, tools/radv-windows/0004-gfx12-memory-and-shared-images.patch, tools/radv-windows/0005-dxgi-present.patch …)_
- `fe7b72a6c8` 2026-12-26 19:24 [other] fix(radv): gate ray binning guard on on_vkd3d instead of on_wine  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `5f330cc425` 2026-12-26 19:25 [other] fix(shader): update key_sources hashes for on_vkd3d rebase  _(files: crates/jaxe-shader/src/key_sources.rs)_
- `91aab0c159` 2026-12-26 19:25 [other] fix(radv): add GART fallback heap for WDDM2 Lock2 on CPU-visible VRAM  _(files: tools/radv-windows/0006-wddm2-vram-lock2-gart-fallback.patch)_
- `95a50c5c72` 2026-12-26 20:36 [other] docs(radv): document patch 0006, build fixes, and RX 9070 XT ABBA results  _(files: tools/radv-windows/README.md)_
- `884fa92d0b` 2026-12-27 00:52 [other] Merge remote-tracking branch 'upstream/main' into feat/radv-windows-track-a  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/native_render.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/lib.rs …)_
- `f2c32af167` 2026-12-27 00:53 [other] fix(radv-windows): answer FSR 4 WMMA capability query via vkd3d-proton  _(files: tools/radv-windows/amdxc64.c)_
- `4563c30679` 2026-12-27 06:43 [other] Merge remote-tracking branch 'upstream/main' into feat/radv-windows-track-a  _(files: crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/host.rs …)_
- `511d73f8b7` 2026-12-27 06:43 [other] fix(radv): gate relay device-loss query on on_vkd3d instead of on_wine  _(files: crates/jaxe-gpu/src/host.rs)_
- `eba845c9ae` 2026-12-27 09:41 [other] fix(gpu): keep RDNA4 geometry uploads on the tile mapping queue  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/geometry_tests.rs, crates/jaxe-gpu/src/sparse.rs)_
- `0e34130950` 2026-12-27 12:16 [other] docs(radv): update Windows RADV verification and 4bf8bfc ABBA results  _(files: tools/radv-windows/README.md)_
- `68d525c2dd` 2026-12-27 19:12 [shader] Merge remote-tracking branch 'upstream/main' into feat/radv-windows-track-a  _(files: apps/jaxe/build.rs, apps/jaxe/src/main.rs, apps/jaxe/src/subrender.rs, crates/jaxe-gpu/Cargo.toml …)_
- `928a1d78e2` 2026-12-27 19:12 [other] fix(radv): gate RX 7900 mesh trial on on_vkd3d instead of on_wine  _(files: crates/jaxe-gpu/src/pipeline/host.rs)_
- `ac0abd573a` 2026-12-27 20:29 [other] feat(shader): inspect sampler feedback for explicit texture reads  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/host/feedback_probe.hlsl, crates/jaxe-gpu/src/host/feedback_probe.rs, crates/jaxe-shader/src/emit/lower.rs …)_
- `b414a1208e` 2026-12-27 20:29 [other] perf(gpu): limit BC7 row pinning to the working set budget  _(files: crates/jaxe-gpu/src/texevents.rs, crates/jaxe-gpu/src/texevents/hot_pages.rs)_
- `d2cbcc95a5` 2026-12-27 20:29 [other] perf(gpu): retain native compute lists for contact lighting  _(files: crates/jaxe-gpu/src/gpu_cost.rs)_
- `ba7e814eeb` 2026-12-28 03:01 [shader] Merge upstream main for the matched RDNA4 streaming comparison  _(files: apps/jaxe/build.rs, apps/jaxe/src/main.rs, apps/jaxe/src/no_rt.rs, apps/jaxe/src/run.rs …)_
- `0a18c29162` 2026-12-28 03:01 [other] fix(gpu): order RDNA4 geometry tile edits on the copy queue  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/geometry_tests.rs, crates/jaxe-gpu/src/sparse.rs)_
- `3f33160722` 2026-12-29 05:39 [shader] feat(gpu): add streaming budgets and ordered submission trials  _(files: crates/jaxe-core/src/config.rs, crates/jaxe-gpu/src/cardzones.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/ordered_send.rs …)_
- `9d29954a8b` 2026-12-29 05:39 [other] feat(lighting): add screen lighting and extend ray standby  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/screen_light.rs, crates/jaxe-gpu/src/lighting.rs …)_
- `c4b2eb7091` 2026-12-29 05:39 [other] feat(play): add live save copies, presets and verified world entry  _(files: crates/jaxe-hle/src/benchfly.rs, crates/jaxe-hle/src/modules/xgamesave.rs, crates/jaxe-hle/src/modules/xgamesave/sessions.rs, crates/jaxe-hle/src/settings/menu.rs …)_
- `81fc514295` 2026-12-29 05:39 [other] feat(diagnostics): trace presents and replay routes and BC1 work  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/gpu_decode.rs, crates/jaxe-gpu/src/gpu_decode/replay.rs …)_
- `7a5fcd308c` 2026-12-29 06:09 [other] feat(play): switch local profiles and transfer storage during play  _(files: crates/jaxe-hle/src/modules/files.rs, crates/jaxe-hle/src/modules/storage.rs, crates/jaxe-hle/src/modules/xasync.rs, crates/jaxe-hle/src/modules/xgamesave.rs …)_
- `e4c4eee283` 2026-12-29 06:09 [other] feat(diagnostics): capture and replay frame composition on D3D12  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/planes.rs, crates/jaxe-gpu/src/planes/replay.rs)_
- `924da8d267` 2026-12-29 06:48 [shader] feat(streaming): measure shader reads across gathers and history  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/lighting_probe/stats.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/finalgather/2dc364df5d3278b8.compute.hlsl …)_
- `9a1d694498` 2026-12-29 06:48 [other] feat(lighting): use scene depth and reset history across standby  _(files: crates/jaxe-gpu/src/dlss.rs, crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/frame_work.rs, crates/jaxe-gpu/src/fsr.rs …)_
- `3c82170b54` 2026-12-29 08:31 [other] feat(launcher): filter advanced switches and copy Extra settings  _(files: tools/test_rx6000_auto.ps1, tools/test_switches_guide.ps1)_
- `9112d627d9` 2026-12-29 10:15 [other] build(launcher): pin the VISE runner fallback to 1.2.1  _(files: tools/test_vise_menu_key.ps1)_
- `4f305224ff` 2026-12-29 10:15 [other] feat(launcher): offer NoExcuse-SR and native FP8 Exact on Radeon  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/confirm_fp8_exact.py, tools/test_auto_tune.ps1, tools/test_confirm_fp8_exact.py …)_
- `41159e77f2` 2026-12-29 10:18 [other] Merge pull request #941 from SovietBearz0r/feat/radeon-upscaler-options  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/confirm_fp8_exact.py, tools/test_auto_tune.ps1, tools/test_confirm_fp8_exact.py …)_
- `3a14d06c38` 2026-12-29 10:52 [other] fix(gpu): keep submission inline and budget retained uploads  _(files: crates/jaxe-gpu/src/cardzones.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/mip_tiles/tests.rs …)_
- `fc69111ec6` 2026-12-29 13:05 [other] fix(shader): keep reflection prepass masks intact below Ultra  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/reflection_tests.rs, crates/jaxe-shader/src/emit/by_hash/whole.rs, crates/jaxe-shader/src/key_sources.rs)_
- `7cd318bfd6` 2026-12-29 13:06 [other] feat(launcher): keep stock FSR until players select an upscaler  _(files: tools/test_auto_tune.ps1, tools/test_launcher_turkish.ps1, tools/test_native_fsr.ps1, tools/test_native_mochi_ui.ps1)_
- `1d156dd71f` 2026-12-29 13:12 [other] Merge pull request #946 from SovietBearz0r/fix/reflection-prepass-masks  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/reflection_tests.rs, crates/jaxe-shader/src/emit/by_hash/whole.rs, crates/jaxe-shader/src/key_sources.rs)_
- `2627de40ea` 2026-12-29 13:13 [other] Merge pull request #947 from SovietBearz0r/feat/opt-in-radeon-upscalers  _(files: tools/test_auto_tune.ps1, tools/test_launcher_turkish.ps1, tools/test_native_fsr.ps1, tools/test_native_mochi_ui.ps1)_
- `8b7ceed796` 2026-12-29 13:35 [other] feat(gpu): persist BC7 rows across restarts by default  _(files: crates/jaxe-gpu/src/texevents/disk_rows.rs)_
- `e03b1ed2cd` 2026-12-29 13:36 [shader] Merge pull request #934 from SovietBearz0r/feat/streaming-and-submit-workers  _(files: apps/jaxe/build.rs, crates/jaxe-core/src/config.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs …)_
- `9de0d835a1` 2026-12-29 13:39 [other] perf(gpu): share upload signals with graphics by default  _(files: crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/host.rs)_
- `252b3b89bb` 2026-12-29 13:43 [other] Merge pull request #948 from SovietBearz0r/perf/adaptive-upload-signals  _(files: crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/host.rs)_
- `98dce31535` 2026-12-29 13:52 [other] feat(lighting): skip paused builds and defer the compute wait  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/screen_light.hlsl, crates/jaxe-gpu/src/host/screen_light.rs …)_
- `d22011ff3a` 2026-12-29 14:17 [other] feat(gpu): default to full-resolution fog and add a slider  _(files: apps/jaxe/src/fog.rs, apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs …)_
- `b3f674b0e7` 2026-12-29 14:18 [other] Merge pull request #950 from SovietBearz0r/feat/fog-resolution  _(files: apps/jaxe/src/fog.rs, apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs …)_
- `e253801635` 2026-12-29 14:47 [other] fix(gpu): choose the default fog resolution by GPU  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/fog.rs, crates/jaxe-gpu/src/fog/tests.rs, crates/jaxe-gpu/src/host.rs …)_
- `3a37903752` 2026-12-29 14:49 [other] Merge pull request #953 from SovietBearz0r/fix/auto-fog-resolution  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/fog.rs, crates/jaxe-gpu/src/fog/tests.rs, crates/jaxe-gpu/src/host.rs …)_
- `e8d6c6ec77` 2026-12-29 16:35 [other] fix(gpu): preserve water reflections with ray tracing off  _(files: apps/jaxe/src/no_rt.rs)_
- `8933734e8c` 2026-12-29 16:37 [other] Merge pull request #954 from SovietBearz0r/fix/rt-off-water-reflections  _(files: apps/jaxe/src/no_rt.rs)_
- `bf0209883f` 2026-12-29 16:38 [shader] Merge commit '8933734e8c99fa9ac470d62f0c5d9646b5df93b1' into HEAD  _(files: apps/jaxe/build.rs, apps/jaxe/src/fog.rs, apps/jaxe/src/main.rs, apps/jaxe/src/no_rt.rs …)_
- `af1057cb3f` 2026-12-29 16:48 [other] feat(lighting): add optional screen lighting to launcher and F10  _(files: apps/jaxe/src/no_rt.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/cardmem/radeon.rs …)_
- `57ccfdf003` 2026-12-29 16:49 [other] Merge pull request #935 from SovietBearz0r/feat/lighting-and-ray-suspension  _(files: apps/jaxe/src/no_rt.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/cardmem/radeon.rs …)_
- `c14f92e6b7` 2026-12-29 16:51 [other] fix(camera): apply vehicle height before publishing the active pose  _(files: crates/jaxe-hle/src/fov.rs)_
- `92f5fe5d4e` 2026-12-29 16:52 [other] Merge pull request #955 from JaxeMaster/fix/vehicle-hair-908  _(files: crates/jaxe-hle/src/fov.rs)_
- `661437a7e8` 2026-12-29 16:55 [other] feat(launcher): show what Profile selects for each setting  _(files: tools/test_auto_profile.ps1)_
- `09cb1ebbf4` 2026-12-29 16:55 [other] Merge pull request #957 from SovietBearz0r/feat/launcher-profile-values  _(files: tools/test_auto_profile.ps1)_
- `8906364127` 2026-12-29 17:06 [shader] feat(gpu): bring the NVIDIA 4 GB trial to Windows  _(files: apps/jaxe/build.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/ambient.rs, crates/jaxe-gpu/src/descriptor/host.rs …)_
- `6c2eb3004c` 2026-12-29 17:12 [shader] Merge pull request #959 from SovietBearz0r/feat/nvidia-4gb-runtime  _(files: apps/jaxe/build.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/ambient.rs, crates/jaxe-gpu/src/descriptor/host.rs …)_
- `046d4bc0cc` 2026-12-29 19:59 [other] fix(gpu): order RDNA4 geometry edits and uploads on copy (#782)  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/geometry_tests.rs, crates/jaxe-gpu/src/sparse.rs)_
- `86a131297d` 2026-12-29 20:57 [other] Merge pull request #751 from Zalthor/feat/radv-windows-track-a  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/threads.rs, crates/jaxe-gpu/src/pipeline/blobs.rs …)_
- `a326a6216e` 2026-12-29 21:04 [other] Merge pull request #939 from SovietBearz0r  _(files: tools/test_rx6000_auto.ps1, tools/test_switches_guide.ps1)_
- `2c11cfc47a` 2026-12-29 21:06 [other] Merge pull request #932 from SovietBearz0r  _(files: crates/jaxe-hle/src/benchfly.rs, crates/jaxe-hle/src/modules/files.rs, crates/jaxe-hle/src/modules/storage.rs, crates/jaxe-hle/src/modules/xasync.rs …)_
- `e7b7ac8e02` 2026-12-29 21:49 [other] Merge pull request #610 from Zalthor  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/sparse.rs)_
- `fffc403a7a` 2026-12-29 21:49 [other] Merge pull request #613 from Zalthor  _(files: apps/jaxe/src/translate.rs, crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-gpu/src/work.rs, crates/jaxe-shader/src/emit/bitcode.rs …)_
- `2f9f76c258` 2026-12-29 21:57 [other] Merge pull request #933 from SovietBearz0r  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/gpu_decode.rs, crates/jaxe-gpu/src/gpu_decode/replay.rs …)_
- `4cfb950e9c` 2026-12-29 21:59 [other] Merge pull request #825 from SovietBearz0r  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/host/feedback_probe.hlsl, crates/jaxe-gpu/src/host/feedback_probe.rs, crates/jaxe-shader/src/emit/lower.rs …)_
- `e349a89daa` 2026-12-29 22:10 [shader] fix(lighting): restore indirect light automatically with RT off  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/finalgather/2dc364df5d3278b8.compute.hlsl …)_
- `e0921a7c92` 2026-12-29 22:10 [other] fix(lighting): stop High scattering from repeating bright lamps  _(files: crates/jaxe-gpu/src/host/screen_light.hlsl, crates/jaxe-gpu/src/host/screen_light.rs)_
- `5e79f8483c` 2026-12-29 22:11 [shader] Merge pull request #976 from SovietBearz0r/fix/rt-off-lighting  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/host/screen_light.hlsl, crates/jaxe-gpu/src/host/screen_light.rs, crates/jaxe-gpu/src/pipeline/host.rs …)_
- `5d7cf8b2c1` 2026-12-29 23:29 [shader] feat(gpu): add RT-off lighting, replay and streaming trials  _(files: apps/jaxe/build.rs, apps/jaxe/src/main.rs, crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs …)_
- `18edd0d8d3` 2026-12-29 23:43 [shader] Merge pull request #980 from SovietBearz0r/feat/rt-off-and-streaming-trials  _(files: apps/jaxe/build.rs, apps/jaxe/src/main.rs, crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs …)_
- `1cbc2033e2` 2026-12-29 23:45 [shader] merge(gpu): preserve contact compute on the current recording layout  _(files: apps/jaxe/Cargo.toml, apps/jaxe/build.rs, apps/jaxe/src/copyback.rs, apps/jaxe/src/fast_sim.rs …)_
- `3c15a7802b` 2026-12-29 23:49 [other] Merge pull request #826 from JaxeMaster/perf/contact-lighting-queue  _(files: apps/jaxe/src/subrender.rs, crates/jaxe-gpu/src/gpu_cost.rs)_
- `7701a9ec56` 2026-12-29 23:52 [shader] merge(gpu): notify the BC7 worker after releasing the protected row cache  _(files: apps/jaxe/Cargo.toml, apps/jaxe/build.rs, apps/jaxe/src/copyback.rs, apps/jaxe/src/fast_sim.rs …)_
- `095d385b6c` 2026-12-29 23:53 [other] Merge pull request #824 from JaxeMaster/perf/bounded-bc7-page-locks  _(files: crates/jaxe-gpu/src/texevents.rs, crates/jaxe-gpu/src/texevents/hot_pages.rs)_
- `4db77fe97a` 2026-12-30 00:09 [other] perf(gpu): enable automatic submission and streaming policies  _(files: crates/jaxe-gpu/src/host/mip_tiles/tests.rs, crates/jaxe-gpu/src/host/stream_copy.rs, crates/jaxe-gpu/src/host/transfer_lanes.rs, crates/jaxe-gpu/src/lighting.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `4d901129a0` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `4db77fe97a` |
| VictoryX-dev/Revive | `33103b0cdd` |
| gabztoo/LumeGX-RDNA1 | `36f05f5cc0` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `eee554e3dd` |
| apxllxz/Aetos | `61f0ea8e20` |

