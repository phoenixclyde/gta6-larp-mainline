# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-28T08:08:26Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 55 new code commit(s) (compare)

- `05539adbf2` 2026-12-27 02:31 [core] Native: rebase v0.8 GPU, CPU, VRAM, first-compile and feature work onto v0.7.2  _(files: apps/larp/src/native.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/overlay/advisor.rs …)_
- `d6c50c702a` 2026-12-27 02:51 [core] Weather: a used cheat no longer stops the watchdog (#108)  _(files: apps/larp/src/weather.rs, crates/larp-game/src/hooks.rs)_
- `8845fcb11e` 2026-12-27 02:51 [gpu] Native: F9 shows the CPU use Task Manager shows, and queue waits are said per frame of the whole report interval (from #85 and #18)  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/overlay/tequila_perf.rs)_
- `3a8478fe0d` 2026-12-27 02:54 [other] Native: prefer discrete GPUs, tune streaming and split lighting on five workers  _(files: apps/larp/src/native/card.rs)_
- `d3b0a7a4d4` 2026-12-27 02:54 [gpu] Protect RR history on rough reflections and report the evaluated DLSS preset  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlss/bias_mask.rs, crates/larp-gpu/src/rr.rs)_
- `5fa8e9942c` 2026-12-27 03:03 [hle] Support external GameInput mods and report mod job-hook decisions  _(files: apps/larp/src/mods.rs, crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `a2c912dd83` 2026-12-27 03:03 [hle] Sound: 5.1 and 7.1 outputs get surround and not headphone stereo (#103)  _(files: crates/larp-hle/src/spatial_fallback.rs)_
- `a0f582d742` 2026-12-27 03:03 [hle] Native F1: choices match the settings' own and are picked by text; F3 toggles Neural Rendering  _(files: crates/larp-hle/src/settings/menu.rs)_
- `8b24f8ce98` 2026-12-27 04:12 [shader] Native: embed 6 live-verified Wave 24/26 GPU shader winners (85 -> 92 overrides)  _(files: shaders/native/47ec43235084505f.pixel.hlsl, shaders/native/b37565055f2f7d3b.pixel.hlsl, shaders/native/ba8d52f4ea1a1bac.mesh.hlsl)_
- `d51cff0988` 2026-12-27 04:18 [shader] native: drop cf43bdbf mesh override and regressed job phase-park flag  _(files: shaders/native/cf43bdbfc75c9296.mesh.hlsl)_
- `c6cd711364` 2026-12-27 06:51 [shader] native/shaders: embed 7 verified Wave 28 GPU shader overrides (102 total) with HLSL sources  _(files: shaders/native/15c34c906ac8b908.pixel.hlsl, shaders/native/1702071f810bed34.pixel.hlsl, shaders/native/39f0e9aeb156a61c.compute.hlsl, shaders/native/3e6992c064c72c10.mesh.hlsl …)_
- `5ad5684829` 2026-12-27 07:16 [shader] native/shaders: state the dxc command of every embedded DXIL program  _(files: shaders/native/0a5ecfee6b79e13b.compute.hlsl, shaders/native/0c028454b58543f0.compute.hlsl, shaders/native/117143a278e9a631.compute.hlsl, shaders/native/15c34c906ac8b908.pixel.hlsl …)_
- `e0b643cae0` 2026-12-27 07:20 [shader] native/shaders: restore d3bf7d8dc468a3d7.pixel.hlsl and recompile 64ea0f3428db6a24.quad-mask-pixel with QUAD_MASK=1  _(files: shaders/native/488b335d556ef168.pixel.hlsl, shaders/native/64ea0f3428db6a24.pixel.hlsl, shaders/native/BUILD.md, shaders/native/b0e293b1b8fa5a77.pixel.hlsl …)_
- `306ced37ba` 2026-12-27 08:37 [shader] native/shaders: embed 15 verified portable Wave 29 GPU shaders (124 total) with HLSL sources  _(files: shaders/native/0d9d1c59733d6340.mesh.hlsl, shaders/native/0e672d60a143115e.pixel.hlsl, shaders/native/2ee026ab4e20bbd5.mesh.hlsl, shaders/native/321d411b20a35ef9.mesh.hlsl …)_
- `507a263874` 2026-12-27 10:09 [gpu] overlay: F9's first size is a thin strip flush in the corner, in both ways to run the game  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/minibar.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/overlay/tequila_perf.rs …)_
- `25316b753a` 2026-12-27 10:42 [gpu] sky: an older pack or shader folder no longer brings back the blocks in the clouds (LARP_FOG_TARGETS)  _(files: crates/larp-gpu/src/shader_replace.rs)_
- `3efb515e04` 2026-12-27 10:42 [gpu] films: televisions and a new game's beginning are no longer green (LARP_PC_SKIP_FIRST_FILM, LARP_FILM_BLACK)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/modules/bink.rs, crates/larp-hle/src/modules/mod.rs)_
- `a0bfbaf1ac` 2026-12-27 13:21 [hle] Engine & Native: integrate Ememas07 fixes (#146, #147, #153, #155, #156, d8216710, d0448716, e1b81152), cursor hide, and sharp shadows  _(files: apps/larp/build.rs, apps/larp/src/csm_tuning.rs, apps/larp/src/main.rs, apps/larp/src/native.rs …)_
- `c89c15e32a` 2026-12-27 14:28 [core] HDR & UI: add RenoDX HDR mode alongside HDR10 and keep in-game pause menu vanilla  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/hdr.rs, crates/larp-gpu/src/host.rs …)_
- `eb4c468a5b` 2026-12-27 14:34 [other] larp-pack: exclude prebuilt form-0 native_overrides mesh shaders from PACKED_HALVES pack build  _(files: crates/larp-pack/build.rs)_
- `32a62b816d` 2026-12-27 15:34 [shader] Native shaders: drop v0.4.9-disabled foliage mesh overrides (89a62261, adc5c689) and guard bloom downsample against NaN/Inf  _(files: shaders/native/89a622617919c92a.mesh.hlsl, shaders/native/BUILD.md, shaders/native/adc5c689b0552cc2.mesh.hlsl, shaders/native/e6d8226a6870f577.compute.hlsl)_
- `1ddbc2f21b` 2026-12-27 15:48 [gpu] Overlay: cycle F9 through Off -> Mini strip -> Small card -> Full -> Off  _(files: crates/larp-gpu/src/overlay/perf.rs)_
- `6d9864799f` 2026-12-27 16:37 [other] Max Ray Tracing works for players with LARP_PROMOTE_BINDINGS set in Windows  _(files: apps/larp/src/native.rs)_
- `1a7494a1d6` 2026-12-27 16:37 [other] Without Resizable BAR the player is told what to do  _(files: apps/larp/src/native/card.rs)_
- `49e321b81c` 2026-12-27 16:38 [hle] One choice for the DualSense's speaker: all off, only police radio, all on  _(files: crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `1133ded23a` 2026-12-27 16:38 [gpu] Classic's log says which threads work and which wait  _(files: crates/larp-gpu/src/busythreads.rs, crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/lib.rs …)_
- `31c1a99d0b` 2026-12-27 16:50 [core] Yellow filter: how much of the game's warm tint stays (F10, both versions)  _(files: apps/larp/src/run.rs, crates/larp-game/src/settings.rs, crates/larp-hle/src/color_filter.rs, crates/larp-hle/src/lib.rs …)_
- `696b4c1a9d` 2026-12-27 16:50 [core] DLSS 5 NR's four levels are in the menus of both engines  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-hle/src/settings.rs)_
- `4ea5e5df12` 2026-12-27 16:54 [core] Ray Reconstruction: Off, On or Force on  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/rr.rs, crates/larp-hle/src/settings.rs)_
- `84417ca00d` 2026-12-27 16:59 [hle] PlayStation controllers: the triggers don't vibrate while they zoom the map  _(files: crates/larp-hle/src/modules/gameinput/playstation.rs)_
- `b7653b5d4c` 2026-12-27 17:19 [shader] Native: light from other surfaces no longer flashes with DLSS and DLAA  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `79a2a40aab` 2026-12-27 18:09 [other] Merge pull request #3 from recompdev/fix/max-rt-missing-shader  _(files: apps/larp/src/native.rs)_
- `c75b632f06` 2026-12-27 18:09 [other] Merge pull request #4 from recompdev/fix/rebar-explained  _(files: apps/larp/src/native/card.rs)_
- `3b95eeb391` 2026-12-27 18:09 [gpu] Merge pull request #8 from recompdev/feat/classic-busy-threads  _(files: crates/larp-gpu/src/busythreads.rs, crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/lib.rs …)_
- `91eaadb9c4` 2026-12-27 18:09 [core] Merge pull request #1 from recompdev/feat/rr-force-choice  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/rr.rs, crates/larp-hle/src/settings.rs)_
- `899a6255c2` 2026-12-27 18:10 [hle] Merge pull request #5 from recompdev/feat/dualsense-speaker  _(files: crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `1b1becaece` 2026-12-27 18:10 [hle] Merge pull request #11 from recompdev/fix/map-trigger-vibration  _(files: crates/larp-hle/src/modules/gameinput/playstation.rs)_
- `bdf910abd2` 2026-12-27 18:10 [core] Merge main into feat/yellow-filter  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/busythreads.rs …)_
- `1a624bb63c` 2026-12-27 18:10 [core] Merge pull request #6 from recompdev/feat/yellow-filter  _(files: apps/larp/src/run.rs, crates/larp-game/src/settings.rs, crates/larp-hle/src/color_filter.rs, crates/larp-hle/src/lib.rs …)_
- `045ad45037` 2026-12-27 18:11 [core] Merge main into feat/nr-levels  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs …)_
- `3b874ee790` 2026-12-27 18:11 [core] Merge pull request #10 from recompdev/feat/nr-levels  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-hle/src/settings.rs)_
- `2c117b3a9d` 2026-12-27 18:15 [core] Merge remote-tracking branch 'origin/main' into fix/stuck-pipeline  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs …)_
- `9df949ec04` 2026-12-27 18:17 [core] Merge remote-tracking branch 'origin/main' into fix/steady-indirect-light  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs …)_
- `5556429161` 2026-12-27 18:17 [core] Merge remote-tracking branch 'origin/main' into feat/report-problem  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs …)_
- `23f88a3c9b` 2026-12-27 18:27 [shader] Merge fix/steady-indirect-light  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `3f303b3ab0` 2026-12-27 19:05 [other] v0.8: fix Native steady light prepare, stuck-pipeline raise, trail flags, and files test  _(files: apps/larp/src/native/prepare.rs)_
- `e0df9136c9` 2026-12-27 19:12 [gpu] TrueKeys (mouse and keyboard mod) is started in Native, and Tequila yields to it  _(files: apps/larp/src/mods.rs, apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/modules/gameinput.rs …)_
- `ec8af2ab42` 2026-12-27 19:12 [hle] TrueKeys: fix pad call race, mods-dir failure fallback, raw mouse, PE header atomic write, and detection  _(files: crates/larp-hle/src/mouselook.rs, crates/larp-modman/src/truekeys.rs)_
- `33fee1179b` 2026-12-27 19:19 [other] larp-pack: patch single-word pixel wave ballots for non-NVIDIA Wave64 packs  _(files: crates/larp-pack/src/ballots.rs, crates/larp-pack/src/lib.rs)_
- `20357dbe84` 2026-12-27 19:19 [other] larp-pack: sign patched ballots rightly, and only for wide AMD cards  _(files: crates/larp-pack/made-as/lib-without-rays.rs.txt, crates/larp-pack/src/ballots.rs, crates/larp-pack/src/lib.rs)_
- `2f7e013056` 2026-12-28 01:18 [gpu] Changelog: one name for Ememas07  _(files: crates/larp-gpu/src/cardmem.rs)_
- `788881ac30` 2026-12-28 03:27 [other] Native: recover from driver-compiler crashes during shader preparation  _(files: apps/larp/src/native/prepare.rs)_
- `07fdd6c94f` 2026-12-28 03:35 [core] Classic: wait for uninitialized frame pools and guard missing script lists  _(files: apps/larp/src/run.rs, crates/larp-loader/src/crash.rs, crates/larp-loader/src/lib.rs, crates/larp-loader/src/parachute_guard.rs)_
- `490f6709db` 2026-12-28 03:54 [other] Native: fix review findings in streamed RT copies, VRAM fetch-back, GI diffuse hold, and prepare progress  _(files: apps/larp/src/native/prepare.rs)_
- `21ddaa4aa4` 2026-12-28 03:54 [core] Classic: honor LARP_SCRIPT_GUARD=0 when parachute guard is active  _(files: crates/larp-loader/src/parachute_guard.rs)_

## JaxeMaster/Jaxe — 67 new code commit(s) (compare)

- `8658780240` 2026-12-24 03:26 [other] fix(gpu): split placed alias-pool heaps to <= 512 MiB to prevent WDDM VRAM spills  _(files: crates/jaxe-gpu/src/poolheap.rs)_
- `5a116cf028` 2026-12-24 03:32 [other] perf(gpu): claim waited pipelines directly on calling thread before queueing  _(files: crates/jaxe-gpu/src/pipeline/make.rs)_
- `ac32e3144f` 2026-12-26 14:07 [shader] fix(gpu): compare aligned allocation sizes when placing aliases  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs …)_
- `8d066fca34` 2026-12-26 14:13 [shader] fix(gpu): promote worker-only pipelines on a direct claim miss  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs …)_
- `c0db05e8ef` 2026-12-27 09:09 [other] fix(runtime): correct packed shaders and clarify launcher and overlay status (#780)  _(files: crates/jaxe-gpu/src/frame_trace.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-shader/src/emit/container.rs …)_
- `282f4df86d` 2026-12-27 10:27 [other] Merge pull request #609 from Zalthor/perf/direct-claim-waited-pipelines  _(files: crates/jaxe-gpu/src/pipeline/make.rs)_
- `3c91aa7263` 2026-12-27 10:52 [other] feat(gameplay): expand streaming, controls and diagnostic tools  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/frame_trace.rs, crates/jaxe-gpu/src/frame_work.rs …)_
- `3d0aea9545` 2026-12-27 10:54 [other] Merge pull request #783 from JaxeMaster/feat/gameplay-and-streaming-tools  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/frame_trace.rs, crates/jaxe-gpu/src/frame_work.rs …)_
- `a8041f8a89` 2026-12-27 11:01 [other] feat(gameplay): enable split presentation, adaptive FSR and audio defaults  _(files: crates/jaxe-gpu/src/stream_work.rs, crates/jaxe-hle/src/modules/dsp.rs, crates/jaxe-hle/src/modules/gameinput/haptics.rs, tools/test-xefg.ps1 …)_
- `2ce7b08a06` 2026-12-27 11:15 [other] perf(gpu): enable shared alias heaps and search for smaller layouts  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/poolheap.rs, tools/test_lighting_launcher.ps1)_
- `400a86836b` 2026-12-27 11:47 [other] Merge #608 and enable shared alias heap packing by default  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/poolheap.rs, tools/test_lighting_launcher.ps1)_
- `7f01117a3f` 2026-12-27 11:48 [shader] perf(gpu): combine GPU work reductions and shader optimizations  _(files: apps/jaxe/build.rs, apps/jaxe/src/subrender.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/barriers.rs …)_
- `a50aa62121` 2026-12-27 11:54 [other] perf(shader): enable shader work by default and verify rollback  _(files: crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/shader_work.rs)_
- `e7afb2c132` 2026-12-27 11:59 [shader] Merge pull request #791 from JaxeMaster/perf/gpu-and-shader-work  _(files: apps/jaxe/build.rs, apps/jaxe/src/subrender.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/barriers.rs …)_
- `abb3b060e2` 2026-12-27 12:17 [other] feat(launcher): update Kerosene and add upstream updates and rollback  _(files: tools/check_release_zip.py, tools/test_kerosene_keys.cpp, tools/test_launcher_packages.ps1, tools/test_launcher_turkish.ps1 …)_
- `f6e25dfda3` 2026-12-27 12:23 [other] Merge pull request #793 from JaxeMaster/feat/kerosene-update-channels  _(files: tools/check_release_zip.py, tools/test_kerosene_keys.cpp, tools/test_launcher_packages.ps1, tools/test_launcher_turkish.ps1 …)_
- `b938e64e01` 2026-12-27 12:50 [other] fix(benchmark): clear police activity during detached flybys  _(files: crates/jaxe-hle/src/benchfly.rs, crates/jaxe-hle/src/benchfly/law.rs, crates/jaxe-hle/src/benchfly/titlecalls.rs)_
- `fc7ed3150b` 2026-12-27 12:52 [other] fix(launcher): restore Native Mochi downloads from a verified mirror  _(files: tools/test_amdnr_launcher.ps1)_
- `8c727dbe96` 2026-12-27 12:53 [other] test(launcher): run Native Mochi controls through startup  _(files: tools/test_native_mochi_ui.ps1)_
- `030d56956f` 2026-12-27 12:56 [other] Merge pull request #798 from JaxeMaster/fix/native-mochi-download  _(files: tools/test_amdnr_launcher.ps1, tools/test_native_mochi_ui.ps1)_
- `6df7fc5b5c` 2026-12-27 13:05 [other] feat(gpu): enable targeted mesh protection on RX 7900 XT and XTX  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/indirect.rs …)_
- `614ee268b6` 2026-12-27 14:44 [other] feat(hud): show game and cache drive load in F1 and run logs  _(files: crates/jaxe-gpu/src/overlay/drives.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/sensors.rs, crates/jaxe-gpu/src/overlay/threads.rs …)_
- `154a6cffe6` 2026-12-27 15:02 [shader] fix(gpu): restore shader bin offsets to prevent daylight glow  _(files: crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-gpu/src/shader_replace/work_tests.rs, shaders/replace/shader-work/8dd8d739047fe557.compute.hlsl)_
- `a08b056a66` 2026-12-27 15:03 [other] Merge pull request #805 from JaxeMaster/feat/drive-telemetry  _(files: crates/jaxe-gpu/src/overlay/drives.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/sensors.rs, crates/jaxe-gpu/src/overlay/threads.rs …)_
- `be0c2a6dd2` 2026-12-27 15:08 [other] feat(shader): add an opt-in wide LOD workaround for RDNA 3 hangs  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/lod_fades.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs)_
- `d845b004dc` 2026-12-27 15:25 [other] feat(gpu): log current and maximum PCIe links for the rendering GPU  _(files: crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/overlay/drives.rs, crates/jaxe-gpu/src/overlay/pcie.rs …)_
- `35311563e2` 2026-12-27 15:55 [other] feat(bench): skip the intro by default in launcher and unattended runs  _(files: tools/gameplay_runs.py, tools/test_auto_tune.ps1, tools/test_gameplay_runs.py)_
- `f484267907` 2026-12-27 16:26 [other] feat(windows): verify benchmark focus and follow the system theme  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/clock_tests.rs, crates/jaxe-gpu/src/host/window_sample.rs, crates/jaxe-gpu/src/overlay/threads.rs …)_
- `2896f008db` 2026-12-27 18:21 [other] Merge pull request #808 from Dexterzoo/feat/rdna3-wide-lod-fades  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/lod_fades.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs)_
- `4826616c4a` 2026-12-27 18:38 [other] fix(shader): keep the wide LOD trial off main pending testing  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/lod_fades.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs)_
- `7361bb0327` 2026-12-27 19:34 [other] test(overlay): isolate tests that share the top panel  _(files: crates/jaxe-gpu/src/overlay.rs)_
- `94b15b8dd2` 2026-12-27 19:38 [other] fix(launcher): move script shortcuts to the packaged starter  _(files: tools/test_launcher_shortcut.ps1)_
- `3ffa4a1867` 2026-12-27 19:50 [other] fix(launcher): keep shader progress current through compiler exit  _(files: tools/test_launcher_responsiveness.ps1)_
- `c926dcc49c` 2026-12-27 20:26 [shader] feat(gpu): add RT standby, no-RT lighting and VRR pacing (#795)  _(files: apps/jaxe/build.rs, apps/jaxe/src/main.rs, apps/jaxe/src/no_rt.rs, apps/jaxe/src/run.rs …)_
- `9e7bdff608` 2026-12-27 20:27 [other] feat(runtime): extend controller input, save selection and diagnostics (#796)  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/frame_lab.rs …)_
- `ab300cb0bb` 2026-12-27 20:42 [other] perf(gpu): default to RT standby and skip unused passes with RT off  _(files: apps/jaxe/src/no_rt.rs, crates/jaxe-gpu/src/rt.rs)_
- `5930a8afd3` 2026-12-27 20:57 [other] feat(gpu): select RT-off contact lighting and VRR pacing automatically  _(files: crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/frame_schedule.rs, crates/jaxe-gpu/src/host/frame_schedule/panel.rs …)_
- `2e220bd736` 2026-12-27 21:06 [other] fix(gpu): keep delayed RT builds from replacing newer views after resume  _(files: crates/jaxe-gpu/src/rt.rs)_
- `dcf4061c28` 2026-12-27 21:08 [other] perf(gpu): enable in-place mip growth for eligible streamed textures  _(files: crates/jaxe-gpu/src/host/mip_tiles.rs, crates/jaxe-gpu/src/host/mip_tiles/arena.rs, crates/jaxe-gpu/src/host/mip_tiles/tests.rs, crates/jaxe-gpu/src/mips.rs …)_
- `096bf8bfa5` 2026-12-27 21:31 [other] perf(streaming): prioritize late texture reads on busy CPUs  _(files: crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/work.rs, crates/jaxe-hle/src/modules/dstorage.rs …)_
- `28d1c88036` 2026-12-27 21:35 [other] Merge pull request #829 from SovietBearz0r/perf/drive-streaming  _(files: crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/work.rs, crates/jaxe-hle/src/modules/dstorage.rs …)_
- `54ac7712cb` 2026-12-27 21:43 [other] fix(gpu): count compatible records when backing up large caches  _(files: crates/jaxe-gpu/src/pipeline/archive.rs)_
- `8a998066df` 2026-12-27 22:03 [other] fix(launcher): skip moves between overlapping cache folders  _(files: tools/test_launcher_cache.ps1)_
- `538a5e00f3` 2026-12-27 22:19 [other] Merge pull request #819 from SovietBearz0r/test/isolate-overlay-panels  _(files: crates/jaxe-gpu/src/overlay.rs)_
- `0433d3e00b` 2026-12-27 22:20 [other] Merge pull request #820 from SovietBearz0r/fix/repair-launcher-shortcut-target  _(files: tools/test_launcher_shortcut.ps1)_
- `712e0797dd` 2026-12-27 22:20 [other] Merge pull request #822 from SovietBearz0r/fix/final-compiler-summary  _(files: tools/test_launcher_responsiveness.ps1)_
- `56db6b4a00` 2026-12-27 22:20 [other] fix(window): keep Jaxe in the title when frame stats refresh  _(files: crates/jaxe-gpu/src/host.rs)_
- `ad1891eced` 2026-12-27 22:20 [other] Merge pull request #830 from SovietBearz0r/fix/avoid-nested-cache-migration  _(files: tools/test_launcher_cache.ps1)_
- `f46f8b58cb` 2026-12-27 22:21 [other] Merge pull request #832 from SovietBearz0r/fix/count-exported-shader-records  _(files: crates/jaxe-gpu/src/pipeline/archive.rs)_
- `2ce02bcc06` 2026-12-27 22:26 [other] Merge pull request #809 from JaxeMaster/feat/windows-presentation  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/clock_tests.rs, crates/jaxe-gpu/src/host/window_sample.rs, crates/jaxe-gpu/src/overlay/threads.rs …)_
- `1d71dc4ba3` 2026-12-28 04:35 [other] feat(shader): add an opt-in wide LOD workaround for RDNA 3 hangs  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/lod_fades.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs)_
- `6b7e3edf89` 2026-12-28 04:36 [other] test(gpu): isolate depth and compute trials for Waxman hangs  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/pipeline/created.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-gpu/src/pipeline/host/waxman.rs …)_
- `5d0d276ee4` 2026-12-28 05:27 [other] fix(gpu): run the Waxman Island mesh as compute on RDNA 3  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/mesh_emu.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-gpu/src/pipeline/host/waxman.rs …)_
- `96ab275f3b` 2026-12-28 05:33 [other] feat(launcher): support optional native FSR 4 Exact on Radeon  _(files: tools/test_native_fsr.ps1)_
- `9066b1bfbc` 2026-12-28 05:39 [other] fix(gpu): enable the reported mesh workaround on RDNA 3 by default  _(files: crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs …)_
- `7b7265acc5` 2026-12-28 05:43 [other] feat(launcher): select installed FSR 4 Exact on compatible Radeons  _(files: tools/test_launcher_turkish.ps1, tools/test_native_fsr.ps1)_
- `af518df860` 2026-12-28 05:54 [other] fix(launcher): install Prone Firing offline and retain Leonida notices  _(files: tools/check_release_zip.py, tools/test_launcher_responsiveness.ps1, tools/test_launcher_turkish.ps1, tools/test_mod_catalog.ps1 …)_
- `9c1c0758ff` 2026-12-28 05:54 [other] fix(quicksave): update the Jaxe adaptation to SavageCore v0.2.2  _(files: tools/quicksave/README.md, tools/quicksave/build.ps1, tools/quicksave/quicksave.patch)_
- `aeed656901` 2026-12-28 05:55 [other] Merge pull request #849 from JaxeMaster/test/rdna3-waxman-depth  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/mesh_emu.rs, crates/jaxe-gpu/src/pipeline/created.rs, crates/jaxe-gpu/src/pipeline/host.rs …)_
- `5692654c70` 2026-12-28 05:56 [other] Merge pull request #862 from SovietBearz0r/fix/community-mod-updates  _(files: tools/check_release_zip.py, tools/quicksave/README.md, tools/quicksave/build.ps1, tools/quicksave/quicksave.patch …)_
- `d59c1fc621` 2026-12-28 05:58 [other] Merge pull request #858 from SovietBearz0r/feat/native-fsr-exact  _(files: tools/test_launcher_turkish.ps1, tools/test_native_fsr.ps1)_
- `fcb9c13e01` 2026-12-28 06:03 [other] feat(launcher): lock GPU profiles to the detected card  _(files: crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/threads.rs, tools/test_auto_profile.ps1, tools/test_launcher_startup.ps1 …)_
- `3a2ee28e43` 2026-12-28 06:04 [other] test(launcher): load the native FSR selector in Auto Tune checks  _(files: tools/test_auto_tune.ps1)_
- `b4b62753d1` 2026-12-28 06:05 [other] fix(launcher): make Prone Firing opt-in by default  _(files: tools/test_launcher_responsiveness.ps1)_
- `1c37fa6fd6` 2026-12-28 06:09 [other] Merge pull request #864 from SovietBearz0r/feat/lock-detected-gpu-profile  _(files: crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/threads.rs, tools/test_auto_profile.ps1, tools/test_auto_tune.ps1 …)_
- `55106eaa31` 2026-12-28 06:41 [other] feat(gpu): select mesh and lighting fallbacks for older cards  _(files: crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/rdna1.rs …)_
- `34b13e5826` 2026-12-28 07:35 [other] Merge pull request #867 from SovietBearz0r/feat/legacy-gpu-compatibility  _(files: crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/rdna1.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 3 new code commit(s) (compare)

- `fe96aceb73` 2026-12-27 10:47 [core] Glass menus, graphics levels that ask first, shaders made ready, finer textures sooner, crash guards  _(files: apps/larp/Cargo.toml, apps/larp/src/entry_type.rs, apps/larp/src/hooks.rs, apps/larp/src/main.rs …)_
- `316768fb70` 2026-12-28 00:24 [core] 3.1: late textures and pop-in, latency of generated frames, more of the port in the native version  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/panel.rs, crates/larp-game/src/panel/words.rs …)_
- `f075d0b399` 2026-12-28 02:03 [gpu] 3.2: mods of the port in the native version, a page for mods, hitches that come like a clock  _(files: apps/larp/src/mods.rs, crates/larp-gpu/src/drivercache.rs, crates/larp-gpu/src/hitchstacks.rs, crates/larp-gpu/src/host.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `7a1051a234` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `34b13e5826` |
| VictoryX-dev/Revive | `629f4dd08f` |
| gabztoo/LumeGX-RDNA1 | `c3c5bb1cd3` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `f075d0b399` |
| apxllxz/Aetos | `61f0ea8e20` |

