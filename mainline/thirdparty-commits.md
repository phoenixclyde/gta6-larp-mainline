# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-29T08:21:07Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 55 new code commit(s) (compare-paged)

- `b6a8cb5d0c` 2026-12-29 00:14 [shader] Restore original line endings  _(files: shaders/native/577248728544d74b.compute.hlsl, shaders/native/59b1ba494f18c894.pixel.hlsl, shaders/native/5a51983c7d66607b.compute.hlsl, shaders/native/5b6eed17c131f881.compute.hlsl …)_
- `57e61907dc` 2026-12-29 00:13 [shader] README: remove token address  _(files: shaders/native/577248728544d74b.compute.hlsl, shaders/native/59b1ba494f18c894.pixel.hlsl, shaders/native/5a51983c7d66607b.compute.hlsl, shaders/native/5b6eed17c131f881.compute.hlsl …)_
- `deca1717ed` 2026-12-28 22:19 [core] Merge remote-tracking branch 'origin/feat/neural-rendering-force-on' into release/v0.8.2-rc5  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/dlss/nr/runtime.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `e0c8d19d27` 2026-12-28 22:19 [hle] Merge remote-tracking branch 'origin/fix/lens-flares-milder-floor' into release/v0.8.2-rc5  _(files: crates/larp-hle/src/settings.rs)_
- `62525e2235` 2026-12-28 22:07 [core] Neural Rendering (DLSS 5): add Off / On / Force on choice  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/dlss/nr/runtime.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `34b3c5cc40` 2026-12-28 22:00 [hle] Settings: make night lens-flare resolution floor milder at 1080p and 4K  _(files: crates/larp-hle/src/settings.rs)_
- `448329f114` 2026-12-28 21:42 [core] Merge remote-tracking branch 'origin/feat/pc-icons' into release/v0.8.2-rc5  _(files: crates/larp-game/Cargo.toml, crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/keys.rs, crates/larp-game/src/prompts/keys/art.rs …)_
- `7adf43ad33` 2026-12-28 21:42 [core] Merge remote-tracking branch 'origin/feat/ps5-icons' into release/v0.8.2-rc5  _(files: crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/font.rs, crates/larp-game/src/prompts/hook.rs, crates/larp-game/src/prompts/playstation.rs …)_
- `65f25c221f` 2026-12-28 21:42 [hle] Merge remote-tracking branch 'origin/fix/full-reflections-upscale' into release/v0.8.2-rc5  _(files: crates/larp-hle/src/rtultra.rs)_
- `e4aba01b18` 2026-12-28 21:42 [gpu] Merge remote-tracking branch 'origin/exp/rc4-exp' into release/v0.8.2-rc5  _(files: apps/larp/src/subrender.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/pipeline/created.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `57e0b453cb` 2026-12-28 21:07 [core] Credit AeroWeak by the name asked for  _(files: crates/larp-game/src/prompts/keys.rs, crates/larp-game/src/prompts/keys/art.rs, crates/larp-game/src/prompts/playstation.rs, crates/larp-game/src/prompts/playstation/art.rs)_
- `bf13819b74` 2026-12-28 21:07 [core] Credit AeroWeak, spelled as asked  _(files: crates/larp-game/src/prompts/playstation.rs, crates/larp-game/src/prompts/playstation/art.rs)_
- `ae8f9d2837` 2026-12-28 21:06 [core] Credit aeroWeak by the name asked for  _(files: crates/larp-game/src/prompts/playstation.rs, crates/larp-game/src/prompts/playstation/art.rs)_
- `2b9f69a714` 2026-12-28 21:06 [core] Prompts: keyboard and mouse pictures drawn by Kole and Aero  _(files: crates/larp-game/Cargo.toml, crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/keys.rs, crates/larp-game/src/prompts/keys/art.rs …)_
- `99c37337ea` 2026-12-28 20:28 [core] Prompts: new PlayStation pictures drawn by Kole, the triangle by Aero  _(files: crates/larp-game/src/prompts.rs, crates/larp-game/src/prompts/font.rs, crates/larp-game/src/prompts/hook.rs, crates/larp-game/src/prompts/playstation.rs …)_
- `61772cc218` 2026-12-28 20:20 [hle] Reflections: full-detail ones below Ultra are no longer enlarged as if they were half size  _(files: crates/larp-hle/src/rtultra.rs)_
- `f53981734b` 2026-12-28 18:55 [shader] shaders: guard cloudShadow sample in gather_classified to fix dark sky blocks on RTX 50  _(files: shaders/replace/gather_classified.hlsli)_
- `acfe8783ca` 2026-12-28 18:50 [shader] Add opt-in SDR UI recomposition to Native Streamline DLSS-G  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `dd6d17be87` 2026-12-28 18:50 [gpu] feat: add opt-in validated import for drawn-pipelines.txt  _(files: crates/larp-gpu/src/pipeline/created.rs, crates/larp-gpu/src/pipeline/manifest.rs)_
- `49ba59cf0a` 2026-12-28 18:50 [other] fix(subrender): keep 5 auto workers with async compute below 24 threads  _(files: apps/larp/src/subrender.rs)_
- `40da4924bc` 2026-12-28 18:50 [shader] Native: precompute reflected hit displacement per paired instance  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `b06e36e24c` 2026-12-28 18:41 [gpu] Native & Launcher: choose the performance overlay's key, and keep its mode  _(files: crates/larp-gpu/src/overlay/perf.rs)_
- `8408682a15` 2026-12-28 18:16 [gpu] Merge v0.8.2-rc4 into main  _(files: apps/larp/src/native.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-hle/src/modules/achievements/catalog.rs, crates/larp-hle/src/modules/achievements/names/vi.tsv …)_
- `3b5058341c` 2026-12-28 17:52 [hle] Vietnamese: launcher, trophies and the native version's texts  _(files: crates/larp-hle/src/modules/achievements/catalog.rs, crates/larp-hle/src/modules/achievements/names/vi.tsv)_
- `6e744c5faf` 2026-12-28 17:22 [other] native: write PE checksum and per-install stamp on generated executable  _(files: apps/larp/src/native.rs)_
- `6a560fb83b` 2026-12-28 17:20 [gpu] native: the 1% lows count frames in play again  _(files: crates/larp-gpu/src/overlay/perf.rs)_
- `c9376970cf` 2026-12-28 16:34 [shader] Native: LARP_RDNA2_NIGHT_SHADOWS=0, and build_all knows the program  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `4343b834d8` 2026-12-28 13:40 [core] Merge release/v0.8.2-rc3 into main  _(files: apps/larp/Cargo.toml, apps/larp/src/run.rs, apps/larp/src/weather.rs, crates/larp-core/src/lib.rs …)_
- `0d8eb310dc` 2026-12-28 12:50 [shader] Release prep: update BUILD.md, CHANGELOG, and ATTRIBUTION for v0.8.2-rc3  _(files: shaders/native/BUILD.md)_
- `7d75796598` 2026-12-28 12:49 [gpu] DLSS: the plain picture of an RR miss turns no infinity into light  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlss/menu.rs, crates/larp-gpu/src/dlss/sanitize.rs, shaders/native/build_all.py)_
- `b7e7e972b4` 2026-12-28 12:47 [hle] Pause menu: Exit Game ends the game, in the native and the classic version  _(files: apps/larp/src/run.rs, crates/larp-hle/src/exit_game.rs, crates/larp-hle/src/lib.rs)_
- `f97fb05a2c` 2026-12-28 12:22 [shader] Release prep: update CHANGELOG, ATTRIBUTION, and BUILD.md for v0.8.2-rc3  _(files: shaders/native/BUILD.md)_
- `eb6d73e052` 2026-12-28 12:21 [shader] Native: DLSS 5 no longer lifts or clips black in HDR  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `696157d857` 2026-12-28 12:20 [core] PGO: the training build compiles the same code as the one that uses it (#206)  _(files: apps/larp/Cargo.toml, apps/larp/src/run.rs, crates/larp-core/src/lib.rs, crates/larp-core/src/pgo.rs)_
- `e98480a0ce` 2026-12-28 12:18 [shader] Fix Native concrete road normal gradients under headlights  _(files: shaders/native/BUILD.md, shaders/native/build_all.py, shaders/native/d4f7cbbbf181e452.pixel.hlsl, shaders/native/road_normals.hlsli)_
- `2e845db0d3` 2026-12-28 11:46 [shader] Native: BUILD.md counts raw_energy among the changed programs  _(files: shaders/native/BUILD.md)_
- `ae7d99a52e` 2026-12-28 11:30 [other] Classic: fade the weather where it goes back to the schedule  _(files: apps/larp/src/weather.rs)_
- `afdac31be3` 2026-12-28 11:30 [shader] Native: an endless reflection sample is no white dot with Max Ray Tracing (LARP_RR_RAW_FINITE)  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `496b9ea263` 2026-12-28 11:27 [hle] Input: bindings.ini saves wait for a held file, the game window is not forgotten  _(files: crates/larp-hle/src/mouselook.rs)_
- `798311979e` 2026-12-28 11:27 [gpu] RC2 batch 1: public #200/#177/#201/#193/#194/#196 and Frizzy #30/#32/#35  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/menu.rs)_
- `bc3dd4d68c` 2026-12-28 11:26 [core] Say what a stalled game waits for, and report heap corruption  _(files: crates/larp-loader/src/crash.rs)_
- `1c78bcfe54` 2026-12-28 10:02 [core] Full-detail reflections, off by default, in Classic, Native and the launcher  _(files: apps/larp/src/gi_ultra.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `1f8eb01c3a` 2026-12-28 10:02 [shader] Broadcast fog column depth before classifying sky tiles  _(files: shaders/native/BUILD.md, shaders/native/a3d1a26ad0c8c2cd.compute.hlsl, shaders/native/fog_column.hlsli)_
- `1ddcfeafb6` 2026-12-28 09:47 [hle] Input: bindings.ini saves wait for a held file, the game window is not forgotten  _(files: crates/larp-hle/src/mouselook.rs)_
- `45fa313256` 2026-12-28 09:45 [gpu] RC2 batch 1: public #200/#177/#201/#193/#194/#196 and Frizzy #30/#32/#35  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/menu.rs)_
- `e99e382cc7` 2026-12-28 15:11 [shader] Native: group aligned probe volume reads and reuse lighting viewport loads  _(files: shaders/native/0a5ecfee6b79e13b.compute.hlsl, shaders/native/5a51983c7d66607b.compute.hlsl, shaders/native/5cf00dc39042edaf.compute.hlsl)_
- `9c9b4f6d71` 2026-12-28 15:34 [shader] Native: fog and probe programs read each buffer row once  _(files: shaders/native/6bb493a39685ddcc.compute.hlsl, shaders/native/a3d1a26ad0c8c2cd.compute.hlsl)_
- `0ac0c09d36` 2026-12-28 14:58 [shader] Native: LARP_RDNA2_BENT_CONES=0, and build_all knows the program  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `87f4f149cb` 2026-12-28 08:15 [other] Mods & Launcher: add Mod Manager V2 and Native mod compatibility  _(files: apps/larp/src/native.rs, apps/larp/src/native/modpacks.rs, crates/larp-modman/src/catalog.rs, crates/larp-modman/src/compat.rs …)_
- `b91fb2c355` 2026-12-28 07:06 [core] Full-detail reflections, off by default, in Classic, Native and the launcher  _(files: apps/larp/src/gi_ultra.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_
- `962845d442` 2026-12-28 07:05 [shader] Broadcast fog column depth before classifying sky tiles  _(files: shaders/native/BUILD.md, shaders/native/a3d1a26ad0c8c2cd.compute.hlsl, shaders/native/fog_column.hlsli)_
- `6a68d767aa` 2026-12-28 06:53 [other] Merge pull request #39 from recompdev/feat/mod-manager-v2-vicehook-v2  _(files: apps/larp/src/native.rs, apps/larp/src/native/modpacks.rs, crates/larp-modman/src/catalog.rs, crates/larp-modman/src/compat.rs …)_
- `54bd95d782` 2026-12-28 06:31 [other] Mods & Launcher: add Mod Manager V2 and Native mod compatibility  _(files: apps/larp/src/native.rs, apps/larp/src/native/modpacks.rs, crates/larp-modman/src/catalog.rs, crates/larp-modman/src/compat.rs …)_
- `99b91712db` 2026-12-28 06:26 [gpu] Launcher: opt-in XeSS frame generation (XeMFG and the DLSS INT8 engine)  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/reflex.rs, crates/larp-gpu/src/streamline.rs)_
- `5f27a838fe` 2026-12-28 06:26 [gpu] Docs & Launcher: credit Marc Mas instead of Ememas07  _(files: crates/larp-gpu/src/cardmem.rs)_

## JaxeMaster/Jaxe — 80 new code commit(s) (compare)

- `95c45a3684` 2026-12-24 03:20 [other] fix(formats): guard AVX2/BMI2 packed BC7 path on pre-Zen 3 AMD CPUs  _(files: crates/jaxe-formats/src/bcpack/avx2.rs)_
- `ba21930c11` 2026-12-26 14:07 [shader] test(formats): check AMD dispatch and verify BC7 strip output  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs …)_
- `2d9662db07` 2026-12-27 23:15 [other] feat(input): start and hack cars with the mouse without Alt  _(files: crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/snapgun.rs)_
- `4651cde18e` 2026-12-27 23:17 [other] fix(input): show the rev prompt straight after a car start  _(files: crates/jaxe-hle/src/revstep.rs, crates/jaxe-hle/src/snapgun.rs)_
- `4e72fe8e3c` 2026-12-28 02:53 [other] fix(streaming): give the texture record pool room for 60,000 textures  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `7c55838e20` 2026-12-28 03:18 [other] fix(streaming): go on waiting where the title would stop itself  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs)_
- `10691325f6` 2026-12-28 03:18 [other] fix(loader): pass over a pack entry that has no type  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/entry_types.rs, apps/jaxe/src/run.rs …)_
- `43145cdb78` 2026-12-28 03:35 [other] fix(streaming): keep a slot a storage read still writes out of reuse  _(files: crates/jaxe-gpu/src/pager.rs)_
- `8b15c51b93` 2026-12-28 04:05 [other] fix(jobs): keep the title's last eight wait events in use  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `cb45e4599d` 2026-12-28 04:39 [other] fix(benchmark): pause the clock without a zero the title divides by  _(files: crates/jaxe-hle/src/benchfly.rs)_
- `1aa48b0e24` 2026-12-28 04:57 [other] fix(runtime): leave out a name the title's full set has no room for  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `c8acbec9be` 2026-12-28 05:17 [other] fix(gpu): do not call the FSR runtime on a removed device  _(files: crates/jaxe-gpu/src/ffx.rs, crates/jaxe-gpu/src/fsr.rs)_
- `4f53c882f4` 2026-12-28 07:35 [other] perf(gpu): reuse the texture entry when checking a held slot  _(files: crates/jaxe-gpu/src/texevents.rs, crates/jaxe-gpu/src/texevents/lookup_tests.rs)_
- `9bd9e1d34c` 2026-12-28 07:35 [other] fix(audio): change a voice's shared words in one step  _(files: crates/jaxe-hle/src/modules/audio.rs)_
- `4721a364b7` 2026-12-28 08:16 [other] feat(launcher): select a lighter profile for 4 GB NVIDIA cards  _(files: tools/test_auto_profile.ps1)_
- `d7c01ea62a` 2026-12-28 08:37 [other] feat(launcher): offer experimental FSR 4.1.2 Lite in Upscaler  _(files: tools/test_native_fsr.ps1, tools/test_native_mochi_ui.ps1)_
- `e5d52fe335` 2026-12-28 08:44 [other] Merge pull request #868 from SovietBearz0r/perf/reuse-texture-entry  _(files: crates/jaxe-gpu/src/texevents.rs, crates/jaxe-gpu/src/texevents/lookup_tests.rs)_
- `fe3b5064a9` 2026-12-28 08:44 [other] Merge pull request #870 from SovietBearz0r/feat/nvidia-4gb-profile  _(files: tools/test_auto_profile.ps1)_
- `73e3be7d91` 2026-12-28 08:45 [other] Merge pull request #871 from JaxeMaster/feat/fsr-lite-dropdown  _(files: tools/test_native_fsr.ps1, tools/test_native_mochi_ui.ps1)_
- `cac3ba97e8` 2026-12-28 09:19 [other] perf(gpu): tune shader, upload and RT memory choices for RX 6000  _(files: crates/jaxe-gpu/src/bufobj.rs, crates/jaxe-gpu/src/cardmem/auto.rs, crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/host.rs …)_
- `e9b9b86d03` 2026-12-28 09:23 [other] Merge pull request #875 from SovietBearz0r/perf/rx6000-adaptive  _(files: crates/jaxe-gpu/src/bufobj.rs, crates/jaxe-gpu/src/cardmem/auto.rs, crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/host.rs …)_
- `fcd26e20e1` 2026-12-28 09:25 [other] fix(runtime): initialize name set output without reading its old value  _(files: apps/jaxe/src/hooks.rs)_
- `ffcb6a47e0` 2026-12-28 09:25 [other] fix(streaming): keep the larger texture pool opt-in pending stress tests  _(files: apps/jaxe/src/hooks.rs)_
- `29cde84333` 2026-12-28 09:25 [other] fix(gpu): check device status at each FidelityFX call  _(files: crates/jaxe-gpu/src/ffx.rs, crates/jaxe-gpu/src/fsr.rs, crates/jaxe-gpu/src/fsrfg.rs)_
- `7e5a80584b` 2026-12-28 09:26 [other] Merge main and keep both texture switch references  _(files: crates/jaxe-gpu/src/bufobj.rs, crates/jaxe-gpu/src/cardmem/auto.rs, crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/draw.rs …)_
- `3f93e87cd9` 2026-12-28 09:29 [other] Merge pull request #850 from E1kka/fix/name-set-full  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `ef5df9257c` 2026-12-28 09:30 [other] Merge pull request #851 from E1kka/fix/streaming-stop  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs)_
- `499fe87679` 2026-12-28 09:30 [other] Merge pull request #852 from E1kka/fix/pack-entry-type  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/entry_types.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `414fb28e7e` 2026-12-28 09:30 [other] Merge pull request #853 from E1kka/fix/texture-record-pool  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `e66578d42d` 2026-12-28 09:30 [other] Merge pull request #854 from E1kka/fix/benchmark-clock-pause  _(files: crates/jaxe-hle/src/benchfly.rs)_
- `1ff8396a6f` 2026-12-28 09:30 [other] Merge pull request #855 from E1kka/fix/fsr-removed-device  _(files: crates/jaxe-gpu/src/ffx.rs, crates/jaxe-gpu/src/fsr.rs, crates/jaxe-gpu/src/fsrfg.rs)_
- `67b127923b` 2026-12-28 09:30 [other] Merge pull request #856 from E1kka/fix/wait-event-places  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `742fc0da66` 2026-12-28 09:30 [other] Merge pull request #857 from E1kka/fix/pager-slots-in-flight  _(files: crates/jaxe-gpu/src/pager.rs)_
- `9446cada7d` 2026-12-28 09:31 [other] Merge pull request #869 from E1kka/fix/audio-voice-words  _(files: crates/jaxe-hle/src/modules/audio.rs)_
- `42fc41d31d` 2026-12-28 09:52 [other] feat(camera): preserve driving follow and customize each view  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/firstperson.rs, crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/modules/gameinput.rs …)_
- `bfaeb5075d` 2026-12-28 09:58 [other] Merge pull request #877 from JaxeMaster/feat/vehicle-camera  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/firstperson.rs, crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/modules/gameinput.rs …)_
- `e02212c158` 2026-12-28 12:02 [other] feat(launcher): offer DittoSR for offline upscaling  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1, tools/test_native_fsr.ps1, tools/test_native_mochi_ui.ps1)_
- `4de7e27b2e` 2026-12-28 12:11 [other] fix(rt): avoid reading a missing geometry index buffer  _(files: apps/jaxe/src/pieces.rs)_
- `0a88aa123e` 2026-12-28 12:11 [shader] feat(gpu): isolate native RDNA4 upload and rendering guards  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs …)_
- `48d8ca3f18` 2026-12-28 12:11 [other] perf(gpu): trial demand-zero mip reads and cache DXR sizing  _(files: crates/jaxe-gpu/src/mips.rs, crates/jaxe-gpu/src/rt.rs, crates/jaxe-gpu/src/rt/prebuild_cache.rs)_
- `0e110d1034` 2026-12-28 12:11 [other] perf(shader): trial bounded placement and validated compute passes  _(files: crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/shader_cache.rs, crates/jaxe-gpu/src/shader_cache/dxc.rs, crates/jaxe-shader/src/emit/bitcode.rs …)_
- `ddb47bcd7e` 2026-12-28 12:14 [other] test(rt): verify indexed and unindexed driver descriptions  _(files: crates/jaxe-gpu/src/rt.rs)_
- `0b928ef4d9` 2026-12-28 12:23 [other] feat(gpu): enable all nine trials by default on native RDNA4  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/shader_cache/dxc.rs, crates/jaxe-shader/src/emit/rdna4.rs)_
- `f73cbc34c6` 2026-12-28 12:41 [other] perf(gpu): reuse texture read buffers and zero large pages on demand  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/mips.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/host.rs …)_
- `12885569a5` 2026-12-28 12:43 [other] fix(overlay): identify upscalers and frame generation routes  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/test_amdnr_launcher.ps1, tools/test_auto_tune.ps1, tools/test_native_fsr.ps1)_
- `bdeb2c3e59` 2026-12-28 12:45 [other] Merge pull request #880 from JaxeMaster/feat/launcher-dittosr  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/test_amdnr_launcher.ps1, tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1 …)_
- `88feb148d6` 2026-12-28 13:30 [other] Merge pull request #883 from JaxeMaster/perf/mip-read-buffers  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/mips.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/host.rs …)_
- `c51971da46` 2026-12-28 13:52 [other] merge main into RDNA4 rendering and share mip read storage  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/mips.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/host.rs …)_
- `12b52233ea` 2026-12-28 13:55 [shader] Merge pull request #881 from SovietBearz0r/feat/rdna4-rendering  _(files: apps/jaxe/build.rs, apps/jaxe/src/pieces.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/barriers.rs …)_
- `937d8b15dc` 2026-12-28 16:09 [other] feat(input): save a PNG with Print Screen while Jaxe has focus  _(files: crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/print_screen.rs …)_
- `a29756c227` 2026-12-28 16:11 [shader] fix(shaders): share each local shadow slot within its own tile  _(files: crates/jaxe-shader/tests/shadow_atlas_slot.rs, shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/96ccb14ef981fd85.compute.hlsl …)_
- `2bf0812a47` 2026-12-28 16:12 [other] fix(settings): restore applied object distance after world setup  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-hle/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `b8a3b22f2b` 2026-12-28 16:12 [other] feat(launcher): enhance PS5 Pro detail on compatible desktops  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-hle/src/settings.rs, tools/test_reflections_launcher.ps1)_
- `b1ac6313e1` 2026-12-28 16:20 [other] Merge pull request #889 from JaxeMaster/feat/print-screen  _(files: crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/print_screen.rs …)_
- `e3c2a5891c` 2026-12-28 18:56 [other] perf(gpu): trace barriers and test BLAS, BC7 and copy fence reuse  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/pieces.rs …)_
- `e46607505b` 2026-12-28 19:16 [shader] Merge pull request #890 from JaxeMaster/fix/shared-graphics-defaults  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-hle/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs …)_
- `e94f4c9d22` 2026-12-28 20:04 [other] fix(camera): apply vehicle height before character processing  _(files: crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/mousehook.rs)_
- `68d4d79468` 2026-12-28 20:05 [other] Merge pull request #909 from JaxeMaster/fix/vehicle-camera-height-908  _(files: crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/mousehook.rs)_
- `fefa440c0f` 2026-12-28 20:05 [other] fix(gpu): retain verified BLAS across interleaved streaming slabs  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/mips.rs …)_
- `9d95cbf8fd` 2026-12-28 20:26 [other] fix(shader): prevent blocky sunlight on Radeon  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/sun_tiles.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `6b6cac0a70` 2026-12-28 20:27 [other] Merge pull request #910 from JaxeMaster/fix/radeon-sun-tile-flags  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/sun_tiles.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `5c296c6305` 2026-12-28 20:35 [other] perf(gpu): retain more small BLAS within fixed memory limits  _(files: crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/rt/static_reuse.rs, crates/jaxe-gpu/src/rt/static_reuse/history.rs, crates/jaxe-gpu/src/rt/static_reuse/pool.rs)_
- `4e17b25859` 2026-12-28 20:38 [other] fix(gpu): report one final outcome per BLAS lookup  _(files: crates/jaxe-gpu/src/rt/static_reuse.rs, crates/jaxe-gpu/src/rt/static_reuse/history.rs)_
- `0a23adc083` 2026-12-28 21:37 [other] feat(simulation): add opt-in work batches and background updates  _(files: apps/jaxe/src/fast_sim.rs, apps/jaxe/src/fast_sim/background.rs, apps/jaxe/src/fast_sim/background/probe.rs, apps/jaxe/src/fast_sim/background/view.rs …)_
- `6309b6d905` 2026-12-28 21:38 [other] Merge pull request #913 from JaxeMaster/feat/experimental-fast-simulation  _(files: apps/jaxe/src/fast_sim.rs, apps/jaxe/src/fast_sim/background.rs, apps/jaxe/src/fast_sim/background/probe.rs, apps/jaxe/src/fast_sim/background/view.rs …)_
- `ea41f98c74` 2026-12-28 22:04 [other] feat(launcher): select legacy hardware and low RAM support automatically  _(files: apps/jaxe/src/main.rs, crates/jaxe-core/src/lib.rs, crates/jaxe-core/src/support.rs, crates/jaxe-gpu/src/host.rs …)_
- `2e44354770` 2026-12-28 22:15 [other] Merge pull request #918 from SovietBearz0r/feat/auto-hardware-support  _(files: apps/jaxe/src/main.rs, crates/jaxe-core/src/lib.rs, crates/jaxe-core/src/support.rs, crates/jaxe-gpu/src/host.rs …)_
- `be255a620f` 2026-12-28 22:23 [other] fix(launcher): bind benchmark shutdown and scoring to one run  _(files: crates/jaxe-gpu/src/perflog.rs, tools/test_compare_perf.ps1, tools/test_cpu_benchmark.ps1)_
- `dd828feada` 2026-12-28 22:23 [other] fix(settings): include Quick controls in search and page reset  _(files: crates/jaxe-core/src/config.rs, crates/jaxe-gpu/src/frame_work.rs, crates/jaxe-gpu/src/nodof.rs, crates/jaxe-hle/src/screenfx.rs …)_
- `d747802f90` 2026-12-28 22:24 [other] perf(gpu): enable verified geometry reuse and copy wait deduplication  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/gpu_cost.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/mips.rs …)_
- `cbf24f719d` 2026-12-28 23:11 [other] feat(loader): enable AVX1 compatibility automatically on older CPUs  _(files: apps/jaxe/src/run.rs, crates/jaxe-loader/src/console_insn.rs, crates/jaxe-loader/src/console_insn/bmi.rs, crates/jaxe-loader/src/console_insn/bmi/tests.rs …)_
- `daee5d0b29` 2026-12-28 23:16 [other] Merge pull request #919 from SovietBearz0r/feat/legacy-avx  _(files: apps/jaxe/src/run.rs, crates/jaxe-loader/src/console_insn.rs, crates/jaxe-loader/src/console_insn/bmi.rs, crates/jaxe-loader/src/console_insn/bmi/tests.rs …)_
- `2cbcd65b70` 2026-12-28 23:29 [other] Merge pull request #744 from xarty-develop  _(files: crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/revstep.rs …)_
- `91a55fdb86` 2026-12-28 23:35 [other] Merge pull request #605 from Zalthor/fix/bc7-packed-amd-pext-guard  _(files: crates/jaxe-formats/src/bcpack.rs, crates/jaxe-formats/src/bcpack/avx2.rs)_
- `ed3b37b18a` 2026-12-28 23:57 [other] feat(renderer): extend native D3D12 command recording  _(files: apps/jaxe/src/copyback.rs, apps/jaxe/src/heap_events.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/native_render.rs …)_
- `bf6a1411f8` 2026-12-28 23:58 [other] Merge pull request #926 from SovietBearz0r/feat/native-render-commands  _(files: apps/jaxe/src/copyback.rs, apps/jaxe/src/heap_events.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/native_render.rs …)_
- `6e08f919e3` 2026-12-29 00:03 [shader] fix(shaders): compute local shadow statistics per tile without races  _(files: crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-shader/tests/shadow_atlas_slot.rs, shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/96ccb14ef981fd85.compute.hlsl …)_
- `b8cf585100` 2026-12-29 00:07 [shader] Merge pull request #927 from JaxeMaster/fix/reduce-local-shadow-tiles  _(files: crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-shader/tests/shadow_atlas_slot.rs, shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/96ccb14ef981fd85.compute.hlsl …)_
- `81e6409a26` 2026-12-29 08:17 [other] fix(input): hide the Windows pointer while the map reticle is active  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/modules/lifecycle.rs, crates/jaxe-hle/src/mousehook.rs)_
- `8175d28ac2` 2026-12-29 08:20 [other] Merge pull request #938 from JaxeMaster/fix/map-reticle-pointer  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/modules/lifecycle.rs, crates/jaxe-hle/src/mousehook.rs)_

## gabztoo/LumeGX-RDNA1 — 105 new code commit(s) (compare)

- `e313b21902` 2026-12-27 21:32 [core] A cap on the real frames, from 15 to 60  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/settings.rs, apps/larp-launcher/src/texts.rs …)_
- `68e06322cc` 2026-12-27 22:52 [gpu] The cap: one deadline with the frame pacer, and the launcher reads it as the game does  _(files: apps/larp-launcher/src/play.rs, crates/larp-gpu/src/frame.rs)_
- `598546573e` 2026-12-28 02:53 [core] FSR frame generation to a frame rate: Auto 30, 40 and 60  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/system.rs, apps/larp-launcher/src/ui.rs …)_
- `5ad29cabd1` 2026-12-28 02:53 [gpu] FSR to a frame rate: falls back to 2x without room, starts anew after a resize, lets the marks go  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fsrfg.rs)_
- `e753bbfa45` 2026-12-28 02:53 [gpu] FSR to a frame rate: the edges as AMD makes them, the car's mark whole  _(files: crates/larp-gpu/src/fgcar/mask.rs)_
- `4f92c14866` 2026-12-28 02:53 [gpu] FSR to a frame rate goes by the camera in a flick  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcar/mask.rs, crates/larp-gpu/src/fgcar/mod.rs, crates/larp-gpu/src/fgcar/turn.hlsl …)_
- `cffcdaa40b` 2026-12-28 02:53 [gpu] FSR to a frame rate: poles, signs and barriers leaving the picture at speed no longer ghost or go missing  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcar/card.rs, crates/larp-gpu/src/fgcar/edge.hlsl, crates/larp-gpu/src/fgcar/edge.rs …)_
- `4c45050b7c` 2026-12-28 03:06 [gpu] MVFG: less ghosting and flicker in turns and at speed; even pictures after a late frame  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgpace.rs, crates/larp-gpu/src/fgrate.rs, crates/larp-gpu/src/mvfg.hlsl …)_
- `336bb897ba` 2026-12-28 03:06 [gpu] FSR to a frame rate: shares two helpers with MVFG; docs  _(files: crates/larp-gpu/src/mvfg.rs)_
- `635f51942f` 2026-12-28 03:28 [gpu] FSR to a frame rate: a test that takes either line ending  _(files: crates/larp-gpu/src/fgcar/edge.rs)_
- `73bbdda218` 2026-12-28 05:32 [core] Crash records: whole, sooner, and with more to go by  _(files: apps/larp-launcher/src/services.rs, apps/larp-launcher/src/texts_more.rs, apps/larp-launcher/src/ui.rs, apps/larp/src/run.rs …)_
- `d7f4253cc8` 2026-12-28 05:32 [gpu] A card found lost as a picture is put up ends the run there, with a report  _(files: crates/larp-gpu/src/cardmarks.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/dlssfg.rs …)_
- `03c6df0bc0` 2026-12-28 05:32 [core] Start: a game file that is missing, damaged or in use is named, and refused writes are borne  _(files: apps/larp-launcher/src/gamefiles.rs, apps/larp-launcher/src/main.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/services.rs …)_
- `f3dee440fc` 2026-12-28 05:32 [core] A script's call on an object that is gone is answered where nothing uses the answer  _(files: apps/larp/src/main.rs, apps/larp/src/run.rs, apps/larp/src/session_end.rs, crates/larp-game/src/faults.rs …)_
- `94f0322615` 2026-12-28 05:32 [gpu] Our passes read and write no memory that is not there  _(files: crates/larp-gpu/build.rs, crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/draw/shade.rs …)_
- `092c3489d6` 2026-12-28 05:32 [gpu] Finished lists come back on a very busy PC too, and are used again with their buffers  _(files: crates/larp-gpu/src/budgets.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/host/list_objects.rs …)_
- `da8cce4c56` 2026-12-28 05:32 [gpu] Ray tracing: structures are built and updated only from shapes that are there  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/rt.rs, crates/larp-gpu/src/sparse.rs, crates/larp-gpu/src/sparse/tests.rs …)_
- `8b37ccb6ae` 2026-12-28 05:32 [hle] Storage: the game's oldest reads go first (LARP_DSTORAGE_OLDEST_FIRST)  _(files: crates/larp-hle/src/modules/dstorage.rs, crates/larp-hle/src/modules/dstorage/past_cache.rs, crates/larp-hle/src/modules/dstorage/readmem.rs, crates/larp-hle/src/modules/dstorage/stats.rs …)_
- `b03478dfad` 2026-12-28 05:32 [core] Streamed pool: room made while a load is refused counts, and the log says what waits  _(files: crates/larp-game/src/hooks.rs, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/dlss/ahead.rs, crates/larp-gpu/src/pager.rs …)_
- `3deb1a10cd` 2026-12-28 05:32 [gpu] Full card: textures come back once there is room, and lose one level at most  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/demoted.rs, crates/larp-gpu/src/hostmem.rs, crates/larp-gpu/src/lib.rs …)_
- `bc3b660d76` 2026-12-28 05:32 [gpu] Less card memory: small depth textures share heaps, and the start of a texture is kept  _(files: apps/larp/src/constant_heap/tests.rs, crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/heaps.rs …)_
- `ad3cce8f20` 2026-12-28 05:32 [gpu] Less work for the processor while the game records and submits  _(files: apps/larp/src/heap_events.rs, apps/larp/src/hitloops.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/draw/direct.rs …)_
- `9653cd8aad` 2026-12-28 05:32 [gpu] Mesh records: a draw of depth alone is bound once (LARP_MESH_DEPTH_BIND)  _(files: crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/draw/again_tests.rs, crates/larp-gpu/src/draw/once_tests.rs …)_
- `f7c0d44a3c` 2026-12-28 05:32 [gpu] RX 5000: shorter pixel programs  _(files: crates/larp-gpu/src/half_check.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/pipeline/madelist.rs, crates/larp-gpu/src/shader_manifest.rs …)_
- `ca9cb419f6` 2026-12-28 05:32 [gpu] Shorter shaders on every card, with the same results  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/shader_manifest.rs, crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/class_tests.rs …)_
- `f649526305` 2026-12-28 05:32 [core] Glass: no fine bands, no lamps missing at its edges, fewer black squares  _(files: crates/larp-game/src/settings.rs, crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/code.rs, crates/larp-shader/src/emit/by_hash/half_lanes.rs …)_
- `0d4cff1712` 2026-12-28 05:32 [gpu] Lamps: even edges of ray-traced shadows, and glints that fade as in the game  _(files: crates/larp-gpu/src/shader_replace.rs, shaders/replace/07c93bfb77fecebb.compute.hlsl, shaders/replace/4e816e1ef600ddcf.compute.hlsl, shaders/replace/c07823591d4c66c0.compute.hlsl …)_
- `71e138432d` 2026-12-28 05:32 [gpu] Normal lighting in rooms works on a full card and at every light quality  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/cardmem.rs …)_
- `5cd5bcfc26` 2026-12-28 05:32 [gpu] Simple lighting: a brighter room's level can stay behind, and trials for the street  _(files: crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes/histfill.rs, crates/larp-gpu/src/screenprobes/lamppics.rs, crates/larp-gpu/src/screenprobes/simple.rs …)_
- `05a34f606a` 2026-12-28 05:32 [gpu] Our lighting does less work that nobody sees  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/bounce.rs …)_
- `9e45655286` 2026-12-28 05:32 [core] Light to try, all off by default  _(files: apps/larp/src/hairbox.rs, apps/larp/src/hooks.rs, apps/larp/src/main.rs, apps/larp/src/run.rs …)_
- `6d75ed22bb` 2026-12-28 05:32 [gpu] Frame generation: the black bars are no part of the scene, and MVFG no longer stops the game  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/fgbars.rs, crates/larp-gpu/src/host.rs …)_
- `31e339f669` 2026-12-28 05:32 [hle] Sound: a packet that cannot be decoded silences its own voice alone  _(files: apps/larp/src/hooks.rs, crates/larp-hle/src/modules/apu.rs, crates/larp-hle/src/modules/apu/reuse.rs, crates/larp-hle/src/modules/audio.rs …)_
- `0c66340163` 2026-12-28 05:32 [core] Focus: with the upscaler off on a Series S its mask is brought to the picture's size (LARP_OWN_UPSCALER_MASK)  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs)_
- `a9aae3ef55` 2026-12-28 05:32 [hle] F10: the restart waits for the old game to end and for a save being written  _(files: apps/larp-launcher/src/services.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs, apps/larp-launcher/src/ui.rs …)_
- `761602792b` 2026-12-28 05:32 [other] Launcher: a settings file is never left cut short, and two PLAYs start one game  _(files: apps/larp-launcher/src/keptcopy.rs, apps/larp-launcher/src/main.rs, apps/larp-launcher/src/paths.rs, apps/larp-launcher/src/play.rs …)_
- `37e8074044` 2026-12-28 05:32 [core] Launcher: says when the shader cache has become large, and removes what is no longer needed  _(files: apps/larp-launcher/src/cachesize.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/main.rs, apps/larp-launcher/src/paths.rs …)_
- `9b3ace42ee` 2026-12-28 05:32 [core] F10 and launcher: only what the card can use, the size really drawn, and whether ReBAR is in use  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/system.rs …)_
- `8c2928064d` 2026-12-28 05:32 [core] To find late frames: what the game's update waits for (LARP_FRAME_TIMELINE)  _(files: apps/larp/src/main.rs, apps/larp/src/run.rs, apps/larp/src/title_lock.rs, apps/larp/src/title_lock/tests.rs …)_
- `4365408530` 2026-12-28 06:05 [gpu] Merge pull request #355 from Ticklect: MVFG with less ghosting and flicker in turns and at speed  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgpace.rs, crates/larp-gpu/src/fgrate.rs, crates/larp-gpu/src/mvfg.hlsl …)_
- `2f5a6ee794` 2026-12-28 06:05 [gpu] MVFG: the passes for a scope only where one is looked through, and switches for the new rules  _(files: crates/larp-gpu/src/fgscope.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `e0d301be3f` 2026-12-28 06:05 [core] Merge pull request #356 from Ticklect: FSR frame generation to a frame rate (Auto 30, 40 and 60)  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/system.rs, apps/larp-launcher/src/ui.rs …)_
- `81afb8c176` 2026-12-28 06:05 [gpu] FSR to a frame rate: its programs are made beside the game, and it stays at 2x where a pass is refused  _(files: apps/larp-launcher/src/interior.rs, crates/larp-gpu/src/fgcar/edge.rs, crates/larp-gpu/src/fgcar/mod.rs, crates/larp-gpu/src/fgcar/swap.rs …)_
- `527e4e7900` 2026-12-28 06:05 [other] Docs: one row for each switch that had two, and the languages there are  _(files: apps/larp/src/main.rs)_
- `1bb52d7334` 2026-12-28 06:05 [other] log_report: read the quality cut and frame generation lines the logs now have  _(files: tools/log_report.py, tools/test_log_report_current.py)_
- `0422e592fc` 2026-12-28 06:05 [other] comparar_fps: show the CPU times of current logs again  _(files: tools/comparar_fps.py, tools/test_comparar_fps.py)_
- `41ece9eb97` 2026-12-28 06:05 [other] log_report: hide whole paths when a folder's name has spaces  _(files: tools/log_report.py, tools/test_log_report.py)_
- `589264ebf4` 2026-12-28 06:05 [other] log_report: hide paths with doubled separators and spaces too  _(files: tools/log_report.py, tools/test_log_report.py)_
- `91c07276bc` 2026-12-28 06:05 [other] Launcher: "Automatic (Windows' language)" gives the game that language, not English  _(files: apps/larp-launcher/src/play.rs)_
- `0a12bdfe2a` 2026-12-28 06:05 [core] Merge pull request #346 from Ticklect: a cap on the real frames, from 15 to 60  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/settings.rs, apps/larp-launcher/src/texts.rs …)_
- `3cf20574d9` 2026-12-28 06:05 [gpu] Real frame cap: loading screens and films go by the game's own cap, and nothing is held before the first tick  _(files: apps/larp/src/hooks.rs, crates/larp-gpu/src/fgrate.rs, crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/frame/real.rs …)_
- `10bcd53b2b` 2026-12-28 06:05 [other] Launcher: the Balanced profile's description says 60 FPS, as it sets  _(files: apps/larp-launcher/src/profiles.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs)_
- `d70d9e4d1d` 2026-12-28 06:05 [gpu] The log's FPS line tells its whole window again, for comparar_fps.py  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/host/window.rs)_
- `3aa72bfc6b` 2026-12-28 06:05 [other] Downloads: nothing is left of one that fails, and a body cut short is a failure  _(files: crates/larp-net/src/lib.rs)_
- `5190867c64` 2026-12-28 06:05 [other] Downloads: an address's host ends at its query or fragment too  _(files: crates/larp-net/src/lib.rs)_
- `8042f1fe41` 2026-12-28 06:05 [core] larp-core, larp-game: build and test off Windows again  _(files: crates/larp-core/src/refused.rs, crates/larp-core/src/stack.rs, crates/larp-game/Cargo.toml)_
- `e9cb9cbcc4` 2026-12-28 06:05 [other] larp-achievements: read a sessions.json saved with a byte order mark  _(files: crates/larp-achievements/src/sessions.rs)_
- `00c7970ad2` 2026-12-28 06:05 [other] launcher: read controls.ini as the game does  _(files: apps/larp-launcher/src/play.rs)_
- `e57309cb34` 2026-12-28 06:05 [other] Hero: Framing::Cover no longer panics on some sizes  _(files: crates/lumegx-hero/src/hero.rs)_
- `3c1e7130dc` 2026-12-28 06:05 [hle] Mouse and keyboard: a trigger on Mouse3 to Mouse5 works at the wheel  _(files: crates/larp-hle/src/modules/gameinput/mouse.rs)_
- `6df9ada16d` 2026-12-28 06:05 [other] zip-logs: take the play log of a program built from source  _(files: apps/larp/src/ziplogs.rs)_
- `e9c264480f` 2026-12-28 06:05 [hle] controls.ini: a change from the menu keeps the line's comment  _(files: crates/larp-hle/src/modules/gameinput/mouse.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/extra.rs, crates/larp-hle/src/settings/file.rs)_
- `366c551082` 2026-12-28 06:05 [hle] settings clean: keep the value in use above a bad one of its key  _(files: crates/larp-hle/src/settings/check.rs)_
- `a4b4ee795b` 2026-12-28 06:05 [other] launcher: tell cards and crashes apart in the community's reports  _(files: apps/larp-launcher/src/community.rs, apps/larp-launcher/src/news.rs)_
- `442f441b31` 2026-12-28 06:05 [other] GFx: copied sprites no longer take the id of an external image  _(files: crates/larp-formats/src/gfx.rs)_
- `6b6b5fa1db` 2026-12-28 06:05 [other] launcher: a crash report says why the layer panicked  _(files: apps/larp-launcher/src/services.rs)_
- `09187a86e9` 2026-12-28 06:05 [hle] larp-hle: inline_comment is there outside the tests too  _(files: crates/larp-hle/src/settings.rs)_
- `e2eccb5f9b` 2026-12-28 06:05 [core] Merge the fixes of pull request #354 by WikiDu  _(files: apps/larp-launcher/src/community.rs, apps/larp-launcher/src/news.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/profiles.rs …)_
- `3f63f1c988` 2026-12-28 06:05 [other] Downloads, zip-logs and the launcher's language: what the fixes of #354 left open  _(files: apps/larp-launcher/src/services.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs, apps/larp/src/ziplogs.rs …)_
- `292df3bfaf` 2026-12-28 06:05 [other] Launcher: after a crash it asks whether to send the logs  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/settings.rs …)_
- `54e4b997b9` 2026-12-28 06:05 [core] The upscaler's render size can be set freely, from 33% to 100%  _(files: apps/larp-launcher/src/center.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/profiles.rs …)_
- `a8f219c85d` 2026-12-28 06:05 [gpu] FSR to a frame rate: without room for its pictures it goes to 2x, and a kept rate stays in the launcher's list  _(files: apps/larp-launcher/src/ui.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgcommit.rs, crates/larp-gpu/src/fsrfg.rs)_
- `06f4f32007` 2026-12-28 06:05 [gpu] Log: the longest call that gave finished lists back, and the longest freeing of scratch memory  _(files: crates/larp-gpu/src/frame/real.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/listpool.rs)_
- `da6873c87c` 2026-12-28 06:05 [gpu] On by default after a look: Focus with the upscaler off, Simple lighting's dark rooms, glass, and MVFG's car windows and road  _(files: apps/larp/src/hooks.rs, crates/larp-gpu/src/mvfg.rs, crates/larp-gpu/src/screenprobes/histfill.rs, crates/larp-gpu/src/screenprobes/simple/room.rs …)_
- `4195f93107` 2026-12-28 07:25 [gpu] Light by night: a room seen before no longer lights the street, people or cars (LARP_PROBE_KEPT_NIGHT=0 goes back)  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/kept.rs, crates/larp-gpu/src/screenprobes/rays.rs, crates/larp-gpu/src/screenprobes/rootrun.rs …)_
- `9833c64713` 2026-12-28 10:09 [core] To try: rays of our own for every light probe (LARP_SWRT_EVERY, off)  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs, crates/larp-gpu/build.rs …)_
- `c50da5fdc4` 2026-12-28 10:09 [gpu] Our own light: what is far off, a street at dusk and a new place after a cut have the right light  _(files: crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/kept.rs, crates/larp-gpu/src/screenprobes/rays.rs …)_
- `5bac7b5ec4` 2026-12-28 10:09 [gpu] Indirect light on Low can keep its light over frames, as the other levels do (LARP_LIGHT_LOW_HISTORY)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/lowhistory.rs, crates/larp-gpu/src/screenprobes.rs …)_
- `306eab7e0a` 2026-12-28 13:42 [core] The game's own ray-traced light on cards without ray tracing (LARP_RT_LOWERED)  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs, crates/larp-gpu/src/ambient.rs …)_
- `66c06005c9` 2026-12-28 16:48 [gpu] The game's ray-traced light costs less, and RX 5000 cards read the right tables in it  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/cardmarks.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/lowhistory.rs …)_
- `b0e7147538` 2026-12-28 17:00 [gpu] Ray structures: the builder's stand-in addresses are given out again only once their list has run  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/memory.rs)_
- `41f5b5b7f6` 2026-12-28 17:12 [gpu] Simple light as a flat fill (LARP_SIMPLE_FLAT)  _(files: crates/larp-gpu/src/lighting.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/bodyshade.rs, crates/larp-gpu/src/screenprobes/buffers.rs …)_
- `747911a280` 2026-12-28 17:28 [gpu] The game's ray-traced light for every second pixel or place a frame (LARP_GATHER_HALF, LARP_CACHE_HALF)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/cachehalf.rs, crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/lib.rs …)_
- `ff50a980ff` 2026-12-28 18:22 [gpu] Title memory: copies nobody names are let go, and no page is guarded while its mapping changes  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/memory.rs, crates/larp-gpu/src/rootreads.rs, crates/larp-gpu/src/shadow.rs …)_
- `f20496f284` 2026-12-28 19:05 [core] Two lights to choose from: the game's ray-traced light, and Simple  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/profiles.rs, apps/larp-launcher/src/settings.rs …)_
- `df53bc2f1f` 2026-12-28 19:05 [gpu] Ray structures take card memory only where they are in use (LARP_TREE_ARENA=0 goes back)  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/memory.rs, crates/larp-gpu/src/pipeline/make.rs …)_
- `fabe79d893` 2026-12-28 19:07 [gpu] Lighting on a PC with two cards goes by the card the game runs on  _(files: apps/larp/src/main.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/twolights.rs, crates/larp-hle/src/settings/look.rs)_
- `9a69cb4ba0` 2026-12-28 19:24 [gpu] Ray tracing: skinned people and animals are stored on every AMD card (LARP_FOLD_COUNT_TEST)  _(files: crates/larp-gpu/src/pipeline/madelist.rs, crates/larp-shader/src/emit/bitcode/count_test.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/by_hash.rs …)_
- `3e97037bd7` 2026-12-28 20:30 [gpu] The game's ray-traced light: shorter walks, and the scene's list of parts from the buffer that holds it  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/pipeline/madelist.rs, crates/larp-gpu/src/twolights.rs, crates/larp-shader/src/emit/by_hash.rs …)_
- `ca3b6ae775` 2026-12-28 20:30 [gpu] Ray structures leave out what has no usable place or size; mesh records can skip counts (LARP_MESH_COUNTS, off)  _(files: crates/larp-gpu/src/memory.rs, crates/larp-gpu/src/pipeline/make.rs, crates/larp-gpu/src/twolights.rs, crates/larp-shader/src/emit/by_hash.rs …)_
- `73ad69fa34` 2026-12-28 20:59 [core] Explain F10 graphics options and show measured cost estimates in the existing meter  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/settings.rs, crates/larp-hle/src/settings/look.rs, crates/larp-hle/src/settings/look/meter.rs)_
- `cf5a61dd89` 2026-12-28 21:30 [core] Show what each F10 value costs, from players' logs of PCs like this one  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/caps.rs, crates/larp-gpu/src/lib.rs …)_
- `a4f9b89893` 2026-12-28 22:08 [gpu] The two lights' settings after a look: longer fog steps and the half gather in both  _(files: crates/larp-gpu/src/twolights.rs)_
- `460662c303` 2026-12-28 22:20 [core] Give every upscaler mode its own F10 cost, by card and output  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/caps.rs, crates/larp-gpu/src/dlss.rs …)_
- `9a08bc28c2` 2026-12-28 22:36 [core] Drop the empty F10 meter and say what each quality setting changes  _(files: crates/larp-game/src/settings.rs, crates/larp-hle/src/settings/look.rs, crates/larp-hle/src/settings/look/meter.rs)_
- `134ade1bb8` 2026-12-29 03:24 [core] Merge pull request #374 from Ticklect: F10 says what its graphics settings do and what they cost  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlssfg.rs …)_
- `fe892ccde3` 2026-12-28 23:39 [core] F10: field of view in degrees, the two lights' names, and every language complete  _(files: apps/larp-launcher/src/play.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs, crates/larp-game/src/impact.rs …)_
- `bbba78aab1` 2026-12-29 00:45 [gpu] Fixes a freeze at the world's start: the write guards take only memory the game's own views show  _(files: crates/larp-gpu/src/watch.rs)_
- `6e19067d0e` 2026-12-29 00:46 [core] First start: the ray traced light's shaders are in the shipped list, the slowest first, and a count that stands still says it is working  _(files: crates/larp-game/src/hot_pipelines/b99f876b74d4a77f.txt, crates/larp-gpu/src/pipeline/make.rs)_
- `e70dff85ce` 2026-12-29 00:53 [gpu] Slow frames' lines say who made memory and objects, and what was copied (LARP_SLOW_FRAMES)  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/made.rs, crates/larp-gpu/src/slowframes.rs)_
- `20b62fe153` 2026-12-29 00:59 [gpu] Small copies of title memory are pieces of a standing heap, cleared, not an allocation each (LARP_PLACED_COPIES=0: as before)  _(files: crates/larp-gpu/src/shadow.rs)_
- `8614bc5048` 2026-12-29 01:09 [gpu] Ray traced light: only what shaders read by address gets a copy, not every constant that looks like an address (LARP_RT_NAMES=1: as before)  _(files: crates/larp-gpu/src/memory.rs)_
- `da05783dc6` 2026-12-29 03:40 [gpu] Adapted code names its source in its file's header  _(files: apps/larp/src/hairbox.rs, crates/larp-gpu/src/demoted.rs, crates/larp-gpu/src/rt.rs, crates/larp-hle/src/modules/dstorage/past_cache.rs …)_
- `edeb6d9b03` 2026-12-29 04:24 [gpu] The translation manifest for these sources, with both lights' settings  _(files: crates/larp-gpu/src/shader_manifest.rs, crates/larp-shader/translation-manifest.txt)_
- `36f05f5cc0` 2026-12-29 04:56 [core] Merge pull request #378 from gabztoo/lumegx-1.0.17  _(files: apps/larp-launcher/src/cachesize.rs, apps/larp-launcher/src/center.rs, apps/larp-launcher/src/community.rs, apps/larp-launcher/src/deps.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 1 new code commit(s) (compare)

- `d1163536a3` 2026-12-28 20:31 [gpu] 3.3: fine textures before they are in view, shade under cars with an upscaler, camera cuts in frame generation, presets worked out for the PC  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-loader/src/lib.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `dc9231d5cb` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `8175d28ac2` |
| VictoryX-dev/Revive | `629f4dd08f` |
| gabztoo/LumeGX-RDNA1 | `36f05f5cc0` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `d1163536a3` |
| apxllxz/Aetos | `61f0ea8e20` |

