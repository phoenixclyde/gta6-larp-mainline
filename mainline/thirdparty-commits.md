# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-23T07:16:57Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## JaxeMaster/Jaxe — 91 new code commit(s) (compare)

- `6da520bdfe` 2026-12-21 23:20 [other] fix(launcher): find new releases when GitHub's API limit is used up  _(files: tools/test_launcher_releases.ps1)_
- `890baf22e5` 2026-12-21 23:22 [other] fix(shaders): finish precompilation without repacking the entire cache  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/shader_cache.rs, tools/test_launcher_responsiveness.ps1, tools/test_precompile_cache.py)_
- `5040a63830` 2026-12-22 00:05 [other] perf(launcher): reduce startup work and keep tab changes responsive  _(files: tools/Export-Launcher.ps1, tools/check_release_zip.py, tools/stage-irradiance-limit.ps1, tools/test_auto_profile.ps1 …)_
- `2e33d5f53e` 2026-12-22 00:06 [other] fix(gpu): keep stale lighting masks out of FSR history  _(files: crates/jaxe-gpu/src/dlss.rs, crates/jaxe-gpu/src/fsr.rs)_
- `7a287c1e4b` 2026-12-22 00:09 [other] fix(gpu): order copied textures before FSR samples them  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/fsr.rs)_
- `bea1c2417a` 2026-12-22 00:13 [other] fix(shaders): bound in-game startup waits and recover cached shaders  _(files: crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/pipeline/make/startup_tests.rs, crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-gpu/src/shader_cache/packed.rs …)_
- `e36e68f899` 2026-12-22 00:33 [shader] fix(shaders): improve blocky/powdery vehicle shadows  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/README.md, shaders/replace/fast-cs/34fb51b8a0312e82.compute.hlsl …)_
- `1f145466b9` 2026-12-22 00:59 [other] fix(gpu): stabilize headlight highlights on FSR 4  _(files: crates/jaxe-gpu/src/fsr.rs, crates/jaxe-gpu/src/fsr/highlights.rs)_
- `ab032dda1a` 2026-12-22 01:58 [other] fix(settings): wait for the next start on fields the game makes once  _(files: crates/jaxe-game/src/settings.rs)_
- `34d399cce3` 2026-12-22 02:00 [other] fix(shaders): skip an empty shader-replace folder, and look two levels up only in the build tree  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `bbec09ab93` 2026-12-22 02:04 [other] fix(gpu): turn away three title calls D3D12 refuses  _(files: crates/jaxe-gpu/src/list.rs)_
- `628b138db9` 2026-12-22 02:06 [other] feat(input): the triggers' own vibration on Xbox One and Series pads  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/sdl.rs, crates/jaxe-hle/src/modules/gameinput/steam_input.rs)_
- `345688b52f` 2026-12-22 02:10 [other] feat(settings): 12 more of the game's graphics fields on the Untested page  _(files: crates/jaxe-game/src/settings.rs)_
- `ce0e2eefe3` 2026-12-22 02:12 [other] feat(settings): a Game options page in F10 with 99 of the game's own options  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/settings/file.rs, crates/jaxe-hle/src/settings/menu.rs, crates/jaxe-hle/src/settings/menu/shortcuts.rs)_
- `44e965fd87` 2026-12-22 02:15 [other] feat(display): JAXE_GAME_HZ tells the title of a 120 Hz screen  _(files: crates/jaxe-gpu/src/dxgi.rs)_
- `02c98d7ab6` 2026-12-22 07:54 [other] fix(camera): let V and F10 restore third person when the view sticks  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/firstperson.rs …)_
- `70ddf06a0b` 2026-12-22 08:13 [other] fix(shader): keep RX 6000 texture indices uniform after discard  _(files: crates/jaxe-shader/src/emit/bitcode.rs, crates/jaxe-shader/src/emit/live_lanes.rs, crates/jaxe-shader/tests/rx6000_live.rs)_
- `22df060e97` 2026-12-22 09:41 [shader] fix(shaders): reduce powdery trails on shaded pavement  _(files: shaders/replace/README.md, shaders/replace/fast-cs/34fb51b8a0312e82.compute.hlsl, shaders/replace/lighting-history/34fb51b8a0312e82.compute.hlsl, shaders/replace/motion_denoise.hlsli …)_
- `62f9b93fee` 2026-12-22 10:20 [shader] fix(shaders): recover shaded pavement behind moving vehicles  _(files: shaders/replace/README.md, shaders/replace/fast-cs/34fb51b8a0312e82.compute.hlsl, shaders/replace/lighting-history/34fb51b8a0312e82.compute.hlsl, shaders/replace/motion_denoise.hlsli …)_
- `b5d2df0553` 2026-12-22 11:28 [other] Merge pull request #546 from SovietBearz0r/fix/rx6000-texture-derivatives  _(files: crates/jaxe-shader/src/emit/bitcode.rs, crates/jaxe-shader/src/emit/live_lanes.rs, crates/jaxe-shader/tests/rx6000_live.rs)_
- `949f74ff22` 2026-12-22 11:56 [other] fix(launcher): tie crash reports to the run that failed  _(files: tools/report-relay/README.md, tools/report-relay/src/worker.js, tools/report-relay/test/worker.test.mjs, tools/test_auto_tune.ps1 …)_
- `1f42bfabf6` 2026-12-22 12:06 [other] fix(gpu): drop idle descriptor resources after unlocking the heap  _(files: crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/host.rs)_
- `6fdffd11b8` 2026-12-22 12:06 [other] fix(gpu): allocate mip read buffers before locking the registry  _(files: crates/jaxe-gpu/src/mips.rs)_
- `860476b531` 2026-12-22 12:06 [other] test(gpu): wait for asynchronous tile returns before checking reuse  _(files: crates/jaxe-gpu/src/host/mip_tiles/tests.rs)_
- `1bfaa3a8a0` 2026-12-22 12:06 [other] fix(diagnostics): use the read lock for loose buffer inspection  _(files: crates/jaxe-gpu/src/shadow.rs)_
- `c400156a74` 2026-12-22 12:19 [shader] fix(gpu): filter indirect light before the opaque resolve  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/reflection.rs, crates/jaxe-gpu/src/reflection/despeckle.hlsl, crates/jaxe-gpu/src/shader_replace.rs …)_
- `d5f01977f4` 2026-12-22 12:23 [other] Merge pull request #509 from SovietBearz0r/fix/finish-shader-precompile  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/shader_cache.rs, tools/test_launcher_responsiveness.ps1, tools/test_precompile_cache.py)_
- `b9312fb768` 2026-12-22 12:23 [other] Merge pull request #544 from SovietBearz0r/fix/recover-third-person  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/firstperson.rs …)_
- `011f2ed93d` 2026-12-22 12:23 [other] Merge pull request #548 from SovietBearz0r/fix/crash-report-session  _(files: tools/report-relay/README.md, tools/report-relay/src/worker.js, tools/report-relay/test/worker.test.mjs, tools/test_auto_tune.ps1 …)_
- `cca7c3ad7c` 2026-12-22 12:24 [other] Merge pull request #512 from SovietBearz0r/perf/responsive-launcher  _(files: tools/Export-Launcher.ps1, tools/check_release_zip.py, tools/stage-irradiance-limit.ps1, tools/test_auto_profile.ps1 …)_
- `d501b51faa` 2026-12-22 12:27 [other] Merge pull request #513 from SovietBearz0r/fix/game-shader-startup  _(files: crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/pipeline/make/startup_tests.rs, crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-gpu/src/shader_cache/packed.rs …)_
- `d546a76bbb` 2026-12-22 12:27 [other] Merge pull request #514 from SovietBearz0r/fix/fsr-lighting-masks  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/dlss.rs, crates/jaxe-gpu/src/fsr.rs, crates/jaxe-gpu/src/fsr/highlights.rs)_
- `5a86b09cb4` 2026-12-22 12:28 [shader] Merge pull request #515 from JaxeMaster/fix/denoise-vehicle-shadows  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/reflection.rs, crates/jaxe-gpu/src/reflection/despeckle.hlsl …)_
- `303b01c7f9` 2026-12-22 12:28 [other] Merge pull request #550 from SovietBearz0r/fix/release-resources-outside-heap-lock  _(files: crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/mip_tiles/tests.rs, crates/jaxe-gpu/src/mips.rs …)_
- `e52ee6a070` 2026-12-22 13:02 [other] Merge pull request #531 from Dexterzoo/feat/game-hz  _(files: crates/jaxe-gpu/src/dxgi.rs)_
- `a7aedc96b8` 2026-12-22 13:03 [other] Merge pull request #528 from Dexterzoo/fix/d3d12-call-guards  _(files: crates/jaxe-gpu/src/list.rs)_
- `89c15587b4` 2026-12-22 13:03 [other] Merge pull request #508 from Nahkaisukki/fix/update-check-rate-limit  _(files: tools/test_launcher_releases.ps1)_
- `6de60d69fc` 2026-12-22 13:17 [other] Merge pull request #533 from Dexterzoo/feat/f10-more-graphics-rows  _(files: crates/jaxe-game/src/settings.rs)_
- `ff8ce4f777` 2026-12-22 13:18 [other] fix(input): restore WASD and Alt controls for break-ins  _(files: crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs, crates/jaxe-hle/src/drillhook.rs, crates/jaxe-hle/src/lib.rs …)_
- `8fa757a97c` 2026-12-22 13:21 [other] fix(shaders): keep a mask's lanes known across a plain jump  _(files: crates/jaxe-shader/key-sources/v2026.12.22.2/structure.rs.txt, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/src/structure.rs)_
- `7012161a12` 2026-12-22 14:19 [other] fix(input): restore Xarty's mouse controls for break-ins  _(files: crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs, crates/jaxe-hle/src/drillhook.rs, crates/jaxe-hle/src/lib.rs …)_
- `07fe19e768` 2026-12-22 14:29 [other] fix(input): let drivers hold and fine-tune partial throttle  _(files: crates/jaxe-hle/src/modules/gameinput/analog.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, tools/test_launcher_turkish.ps1)_
- `c36a103636` 2026-12-22 17:23 [other] fix(settings): queue the same valid bookmark shown in Quick  _(files: crates/jaxe-hle/src/benchfly.rs, crates/jaxe-hle/src/settings/activity.rs)_
- `293c1f9b75` 2026-12-22 17:23 [other] fix(gpu): keep FSR advice when the drive flag is zero  _(files: crates/jaxe-gpu/src/frame_lab.rs)_
- `44a50f9f58` 2026-12-22 17:23 [other] test(gpu): wait for asynchronous copy page retirement  _(files: crates/jaxe-gpu/src/heaps/copies.rs)_
- `565b8cf0d2` 2026-12-22 17:23 [other] fix(gpu): retain timestamped lists during sampled empty list skipping  _(files: crates/jaxe-gpu/src/cardzones.rs, crates/jaxe-gpu/src/host.rs)_
- `7b60dcc100` 2026-12-22 17:23 [other] fix(tools): reject missing shader inputs and repeated soak samples  _(files: tools/drive_soak.py, tools/shader_corpus.py, tools/test_frame_work.py)_
- `3a852687bc` 2026-12-22 17:23 [other] test(launcher): stop offscreen fixtures at the startup window call  _(files: tools/test_flicker_launcher.ps1, tools/test_launcher_responsiveness.ps1)_
- `983a16dba0` 2026-12-22 17:23 [other] fix(launcher): install shader packs from both PowerShell ZIP writers  _(files: tools/test_launcher_shaders.ps1)_
- `3b4c054bce` 2026-12-22 18:06 [other] fix(weather): blend late season changes after spawn and cutscenes  _(files: apps/jaxe/src/rain.rs, apps/jaxe/src/weather.rs, crates/jaxe-gpu/src/capture.rs)_
- `db55cbeb91` 2026-12-22 18:16 [other] fix(gpu): rebuild Radeon TLAS and validate bottom-level refits  _(files: crates/jaxe-gpu/src/rt.rs)_
- `bc224bb731` 2026-12-22 18:16 [other] fix(shader): discard killed lanes on tinted Radeon vehicle glass  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/rt.rs, crates/jaxe-shader/key-sources/v2026.12.22.3/emit/mod.rs.txt, crates/jaxe-shader/key-sources/v2026.12.22.3/lib.rs.txt …)_
- `4e6406aa0b` 2026-12-22 18:17 [other] fix(shader): fold the repeated pedestrian search on RDNA 3 and 3.5  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/src/emit/bitcode/opt.rs, crates/jaxe-shader/src/emit/bitcode/opt/ped_search.rs, crates/jaxe-shader/src/emit/by_hash.rs …)_
- `c5e453c16f` 2026-12-22 18:21 [other] fix(gpu): select red-dot sights automatically on supported Radeons  _(files: crates/jaxe-gpu/src/pipeline/host/ret_b.rs, crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-shader/key-sources/v2026.12.22.3/emit/lower.rs.txt, crates/jaxe-shader/src/emit/lower.rs …)_
- `f054e053b6` 2026-12-22 18:42 [other] Merge pull request #567 from SovietBearz0r/fix/transfer-audit  _(files: crates/jaxe-gpu/src/cardzones.rs, crates/jaxe-gpu/src/frame_lab.rs, crates/jaxe-gpu/src/heaps/copies.rs, crates/jaxe-gpu/src/host.rs …)_
- `e74bdcb234` 2026-12-22 18:42 [other] Merge pull request #568 from SovietBearz0r/fix/smooth-weather-handoffs  _(files: apps/jaxe/src/rain.rs, apps/jaxe/src/weather.rs, crates/jaxe-gpu/src/capture.rs)_
- `6572f5b31e` 2026-12-22 18:42 [other] Merge pull request #570 from JaxeMaster/fix/auto-radeon-reticles  _(files: crates/jaxe-gpu/src/pipeline/host/ret_b.rs, crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-shader/key-sources/v2026.12.22.3/emit/lower.rs.txt, crates/jaxe-shader/src/emit/lower.rs …)_
- `e2108da5d7` 2026-12-22 18:43 [other] fix(shader): merge main and retain both sets of cache entries  _(files: apps/jaxe/src/rain.rs, apps/jaxe/src/weather.rs, crates/jaxe-gpu/src/capture.rs, crates/jaxe-gpu/src/cardzones.rs …)_
- `8a28f10475` 2026-12-22 18:44 [other] Merge pull request #569 from SovietBearz0r/fix/radeon-rt-and-shaders  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/rt.rs, crates/jaxe-shader/key-sources/v2026.12.22.3/emit/mod.rs.txt, crates/jaxe-shader/key-sources/v2026.12.22.3/lib.rs.txt …)_
- `84e67089da` 2026-12-22 18:47 [shader] Merge current main into #525 for integration  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/rain.rs …)_
- `f06ef8a176` 2026-12-22 18:51 [other] fix(launcher): keep deferred F10 shadow settings across Play  _(files: crates/jaxe-hle/src/settings/menu.rs, tools/test_reflections_launcher.ps1)_
- `750f5904ea` 2026-12-22 18:51 [other] Merge pull request #525 from Dexterzoo/fix/settings-made-once  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs, tools/test_reflections_launcher.ps1)_
- `e9498ba099` 2026-12-22 18:52 [shader] Merge current main into #526 for integration  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/rain.rs …)_
- `3315b92b69` 2026-12-22 18:55 [other] fix(shaders): load the selected pack before checking the bundle  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `a4a887d200` 2026-12-22 18:55 [other] Merge pull request #526 from Dexterzoo/fix/shader-replace-folder  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `a38a410ef1` 2026-12-22 18:55 [shader] Merge current main into #534 for integration  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/rain.rs …)_
- `c003f9f8b2` 2026-12-22 18:59 [other] fix(settings): connect Game navigation and defer world budgets to startup  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs, crates/jaxe-hle/src/settings/menu/quick.rs)_
- `fa85eadd6b` 2026-12-22 18:59 [other] Merge pull request #534 from Dexterzoo/feat/f10-game-options  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/settings/file.rs, crates/jaxe-hle/src/settings/menu.rs, crates/jaxe-hle/src/settings/menu/quick.rs …)_
- `5995841261` 2026-12-22 19:00 [shader] Merge current main into #529 for integration  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/rain.rs …)_
- `93ec1679ac` 2026-12-22 19:02 [other] fix(input): detect trigger support separately from rumble sends  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/sdl.rs)_
- `e2a810319d` 2026-12-22 19:02 [other] Merge pull request #529 from Dexterzoo/feat/xbox-trigger-rumble  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/sdl.rs, crates/jaxe-hle/src/modules/gameinput/steam_input.rs)_
- `be9d9b9c87` 2026-12-22 19:02 [other] fix(shader): preserve complete EXEC masks across straight jumps  _(files: apps/jaxe/src/rain.rs, apps/jaxe/src/weather.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/capture.rs …)_
- `034c8fecf8` 2026-12-22 19:02 [other] Merge current main into #554 for integration  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/sdl.rs …)_
- `518a8c66eb` 2026-12-22 19:08 [other] Merge pull request #554 from Dexterzoo/fix/lane-masks-after-a-split-block  _(files: crates/jaxe-shader/key-sources/v2026.12.22.2/structure.rs.txt, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/src/structure.rs)_
- `43cfa5adb2` 2026-12-22 19:19 [other] perf(gpu): reuse static geometry and track texture and draw outcomes  _(files: apps/jaxe/src/subrender.rs, crates/jaxe-formats/src/bcpack.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/gpu_decode.rs …)_
- `870bf86714` 2026-12-22 19:47 [other] Merge pull request #575 from SovietBearz0r/perf/transfer-runtime  _(files: apps/jaxe/src/subrender.rs, crates/jaxe-formats/src/bcpack.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/gpu_decode.rs …)_
- `ff9b8b0445` 2026-12-22 19:51 [other] perf(gpu): enable static BLAS reuse and long BC1 chains by default  _(files: crates/jaxe-gpu/src/gpu_decode.rs, crates/jaxe-gpu/src/rt/static_reuse.rs)_
- `fe5aa25952` 2026-12-22 19:52 [other] Merge pull request #576 from SovietBearz0r/perf/enable-geometry-decode  _(files: crates/jaxe-gpu/src/gpu_decode.rs, crates/jaxe-gpu/src/rt/static_reuse.rs)_
- `19d3953950` 2026-12-22 20:43 [other] perf(runtime): stage texture uploads and pace GPU submissions  _(files: crates/jaxe-core/src/config.rs, crates/jaxe-formats/src/bcpack.rs, crates/jaxe-formats/src/bcpack/avx2.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `d9ba955e76` 2026-12-22 20:56 [other] perf(runtime): enable streaming and submission paths by default  _(files: crates/jaxe-core/src/config.rs, crates/jaxe-formats/src/bcpack/avx2.rs, crates/jaxe-gpu/src/host.rs)_
- `d4f9815cd5` 2026-12-22 21:48 [other] fix(gpu): check the direct upload mapping once for AVX2 writes  _(files: crates/jaxe-gpu/src/heapfeed.rs, crates/jaxe-gpu/src/safecopy.rs)_
- `2b74534016` 2026-12-22 22:15 [other] fix(gpu): defer optional NVIDIA mesh builds when Windows memory runs low  _(files: crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/pipeline/make/startup_tests.rs, tools/test_auto_profile.ps1, tools/test_lighting_launcher.ps1)_
- `cccca04a66` 2026-12-22 22:19 [other] fix(formats): keep small BC7 requests on the fast decoder  _(files: crates/jaxe-formats/src/bcpack.rs)_
- `c81754009a` 2026-12-22 22:19 [other] fix(gpu): refill descriptor lanes and cache fragmented misses  _(files: crates/jaxe-gpu/src/descriptor/host.rs)_
- `bbc2f9b172` 2026-12-22 22:19 [other] fix(storage): retain staged destination ranges through completion  _(files: crates/jaxe-hle/src/modules/dstorage.rs)_
- `d3782e4d19` 2026-12-22 22:19 [other] fix(gpu): avoid redundant submission and presentation work  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/frame_schedule.rs, crates/jaxe-gpu/src/host/mip_tiles/tests.rs …)_
- `898418ea8a` 2026-12-22 22:26 [shader] fix(gpu): guard invalid ray binning inputs on Navi 44 and Navi 48  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-gpu/src/shader_replace/updates.rs …)_
- `9f9a88e76a` 2026-12-22 22:48 [other] Merge pull request #577 from SovietBearz0r/perf/stream-and-submit  _(files: crates/jaxe-core/src/config.rs, crates/jaxe-formats/src/bcpack.rs, crates/jaxe-formats/src/bcpack/avx2.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `5744d79581` 2026-12-22 22:48 [other] Merge pull request #581 from SovietBearz0r/fix/nvidia-mesh-warmup  _(files: crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/pipeline/make/startup_tests.rs, tools/test_auto_profile.ps1, tools/test_lighting_launcher.ps1)_
- `edf3c670b9` 2026-12-22 22:48 [shader] Merge pull request #582 from SovietBearz0r/fix/radeon-ray-binning  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-gpu/src/shader_replace/updates.rs …)_
- `f66ddb4bb7` 2026-12-22 22:59 [other] fix(launcher): enable the low-memory guard on NVIDIA Play profiles  _(files: tools/test_auto_profile.ps1)_

## gabztoo/LumeGX-RDNA1 — 2 new code commit(s) (compare)

- `7c28257929` 2026-12-22 22:44 [other] Refresh console picker illustrations in the launcher  _(files: apps/larp-launcher/CREDITS.md, apps/larp-launcher/assets/console/picker.png, apps/larp-launcher/assets/console/ps5-pro-colour.svg, apps/larp-launcher/assets/console/xbox-series-s-colour.svg …)_
- `7498e53dd5` 2026-12-22 23:32 [other] Merge pull request #227 from gabztoo/ticklect/launcher-console-icons  _(files: apps/larp-launcher/CREDITS.md, apps/larp-launcher/assets/console/picker.png, apps/larp-launcher/assets/console/ps5-pro-colour.svg, apps/larp-launcher/assets/console/xbox-series-s-colour.svg …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 10 new code commit(s) (compare)

- `10b02394ab` 2026-12-22 15:14 [core] NVIDIA NIS sharpening on DLSS's picture (third sharpener choice, from VODKA v0.8)  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/nis/LICENSE.txt, crates/larp-gpu/src/nis/NIS_Main.hlsl, crates/larp-gpu/src/nis/NIS_Scaler.h …)_
- `ac56576494` 2026-12-22 15:14 [gpu] Opt-in RAM protection: a hard working-set floor for the game (LARP_WORKING_SET_MIN_MB)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/runtime.rs)_
- `e1bc4c3ed5` 2026-12-22 15:14 [gpu] Achievements (opt-in): the title's own unlock reports, and a Başarımlar page (launcher 2.4)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/werfesr/basarim.rs, crates/larp-hle/src/werfesr/mod.rs)_
- `edc18ebf18` 2026-12-22 15:14 [gpu] System watcher in the log, log analysis reads it, achievements matched to trophies  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/werfesr/mod.rs, crates/larp-hle/src/werfesr/sistem.rs)_
- `daaa450b2d` 2026-12-22 15:14 [core] SHADDER v11.5's crash/hang guards and RAM saving, both opt-in  _(files: apps/larp/Cargo.toml, apps/larp/src/main.rs, apps/larp/src/poolfix.rs, apps/larp/src/poolfull.rs …)_
- `b9d1f2ed89` 2026-12-22 15:14 [gpu] Audit fixes: no cash scan, no file writes on hot threads, device-creation watch, launcher bugs  _(files: crates/larp-gpu/src/drivercache.rs, crates/larp-gpu/src/featlog.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `23b7744b97` 2026-12-22 15:14 [gpu] ram_lean: less RAM held by the engine and the driver (opt-in)  _(files: apps/larp/Cargo.toml, apps/larp/src/heapprof.rs, apps/larp/src/main.rs, crates/larp-gpu/src/heaps.rs …)_
- `7200fa4649` 2026-12-22 15:14 [gpu] ram_prefetch: read the game's paged-out memory back in the background (opt-in)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/werfesr/mod.rs, crates/larp-hle/src/werfesr/ramgeri.rs)_
- `f4310130e4` 2026-12-22 15:30 [gpu] Mouse in the F10 settings menu and the F4 menu  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/modern.rs, crates/larp-hle/src/menumouse.rs, crates/larp-hle/src/modules/gameinput.rs …)_
- `6146304aab` 2026-12-22 15:30 [gpu] Two picture fixes from VODKA 0.9, both opt-in  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/hairtables.rs, crates/larp-gpu/src/host.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `d2f9bf172d` |
| larp-more-better/larp-more-better | `82a3657af3` |
| JaxeMaster/Jaxe | `f66ddb4bb7` |
| VictoryX-dev/Revive | `629f4dd08f` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `7498e53dd5` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `4295461fad` |
| apxllxz/Aetos | `2a08c9bd69` |

