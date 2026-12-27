# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-27T07:17:12Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 25 new code commit(s) (compare-paged)

- `d676bdd11e` 2026-12-26 22:53 [shader] Shaders: the fog's reconstruction writes to the textures the game's program does (reported with the fix by Stervakim in #91, from Ememas07's #95)  _(files: shaders/replace/d9978c76c746d809.compute.tuavs)_
- `b2651d39a1` 2026-12-26 22:48 [other] Native: shared memory without Resizable BAR has to be asked for, NVIDIA's driver is always asked, and an older Windows too (from Ememas07's #67)  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs)_
- `824a036754` 2026-12-26 21:23 [gpu] Trophies: a smaller notice, and its size, place and volume on the launcher's page  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/trophy.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/modules/achievements.rs)_
- `6da4207729` 2026-12-26 19:41 [hle] Trophies: a softer sound, and one of its own for the golden ones  _(files: crates/larp-hle/src/modules/achievements/sound.rs, crates/larp-hle/src/modules/achievements/trophy-gold.wav, crates/larp-hle/src/modules/achievements/trophy.wav, crates/larp-hle/src/modules/achievements/worker.rs)_
- `6b3ef414a8` 2026-12-26 19:34 [gpu] Trophies: a page of their own in the launcher, one notice for both engines with its own sound, and the classic version counts them too  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/overlay.rs, crates/larp-gpu/src/overlay/tequila_ui.rs, crates/larp-gpu/src/overlay/trophy-gold.rgba.zlib …)_
- `f45798f255` 2026-12-26 16:31 [gpu] 0.7.2: keep the packs of 0.7.1, and what a review of the fixes found  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, crates/larp-gpu/src/nvprofile.rs, crates/larp-pack/made-as/bindings.rs.txt …)_
- `54a1893c87` 2026-12-26 15:23 [other] Native: correct local shadows and decals and support Radeon and non-DXR devices  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs, apps/larp/src/native/making.rs, crates/larp-pack/build.rs …)_
- `38c765c8a2` 2026-12-26 15:08 [gpu] Launcher: preserve the caller's NVIDIA cache across UAC and import previous TEQUILA installs  _(files: apps/larp/src/main.rs, crates/larp-gpu/src/nvprofile.rs)_
- `b9cda79d42` 2026-12-26 15:08 [core] Launcher: prepare Native shaders, preserve custom bindings and refine DualSense prompts  _(files: apps/larp/src/main.rs, apps/larp/src/native.rs, apps/larp/src/native/window.rs, crates/larp-game/src/prompts/font.rs …)_
- `10ac44d28d` 2026-12-26 15:08 [other] Native: match adapters, allow shared upload memory and restore mod and Xbox compatibility  _(files: apps/larp/src/native.rs, apps/larp/src/native/card.rs)_
- `ad8ec87a65` 2026-12-26 15:06 [other] Native: fix Series S shadows, texture lifetimes, measurement and presentation  _(files: apps/larp/src/native/prepare.rs)_
- `b44d4c2105` 2026-12-26 05:03 [core] Launcher: keyboard and mouse switch, Aspect ratio, 14 more resolutions  _(files: crates/larp-game/src/settings.rs, crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `d598e58dc5` 2026-12-26 03:47 [hle] DualSense speaker off by default, Hide Pipeline Banner  _(files: crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `4e89a52ceb` 2026-12-26 02:57 [other] Tequila 0.7.1: an update brings all the native version's files  _(files: apps/larp/build.rs, apps/larp/src/native/parts.rs)_
- `2eb92b69a8` 2026-12-26 01:40 [other] Prepare v0.7.0: version, changelog and README  _(files: crates/larp-pack/src/lib.rs)_
- `95ef87616a` 2026-12-26 00:28 [other] launcher: embed native preparation and pipeline progress in Play tab  _(files: apps/larp/src/native.rs, apps/larp/src/native/window.rs)_
- `a58164b506` 2026-12-25 21:56 [gpu] settings: step max_tex_upgrades_per_frame by live VRAM headroom and cap per-frame mip upgrades at 48 MiB in Classic and Native  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/mips.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/tex_upgrades.rs)_
- `9f85e9c483` 2026-12-25 07:28 [gpu] fg: pace unlocked RTX 40 3x/4x like native 2x and add opt-in projection camera and depth separation knobs  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/reflex.rs)_
- `400c81512b` 2026-12-25 07:28 [gpu] gpu: adaptive cardawake thread, upload prelude on NVIDIA, hybrid thin threads, RR view sign, NR backoff, drop low-VRAM present queue default, hair pat  _(files: apps/larp/src/hair.rs, crates/larp-gpu/src/cardawake.rs, crates/larp-gpu/src/dlss/nr.rs, crates/larp-gpu/src/host/upload_prelude.rs …)_
- `c47960fbbe` 2026-12-25 07:28 [gpu] streaming: scale dstorage/mip workers on hybrids, pace uploads at 48 MB, raise calm texture upgrades  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/modules/dstorage.rs …)_
- `a5db9c8d98` 2026-12-25 07:28 [gpu] native: isolate all native shader overrides and retired list out of Classic crates/larp-shader and shaders/replace  _(files: apps/larp/src/native/card.rs, crates/larp-gpu/src/retired_shaders.rs, crates/larp-pack/build.rs, crates/larp-pack/src/lib.rs …)_
- `d3a23989e5` 2026-12-25 04:50 [core] Merge the 0.6.1 hotfix into the native version  _(files: apps/larp/src/main.rs, apps/larp/src/mods.rs, apps/larp/src/run.rs, crates/larp-game/src/settings.rs …)_
- `b52b75e661` 2026-12-25 03:09 [shader] larp-shader: the raw reflections' file is among the translator's sources, so that an edit there renews what was translated with it  _(files: crates/larp-shader/src/lib.rs)_
- `b7866164da` 2026-12-25 02:56 [shader] Merge branch 'refs/heads/native/v060' into native/gaps  _(files: crates/larp-pack/build.rs, crates/larp-pack/src/bindings.rs, crates/larp-pack/src/handed.rs, crates/larp-pack/src/lib.rs …)_
- `0934156e4e` 2026-12-25 01:53 [shader] Merge native/v060: depth copies only where they are needed  _(files: crates/larp-pack/build.rs, crates/larp-pack/src/bindings.rs, crates/larp-pack/src/handed.rs, crates/larp-pack/src/lib.rs …)_

## larp-more-better/larp-more-better — 2 new code commit(s) (compare)

- `8f4174a289` 2026-12-26 11:21 [core] Release Larp More Better v0.9.0 — Moonshot (engine 0274f78c, launcher c26f6738)  _(files: apps/larp-shader-baker/Cargo.toml, apps/larp-shader-baker/build.rs, apps/larp-shader-baker/src/agility.rs, apps/larp-shader-baker/src/bake.rs …)_
- `8e9044a022` 2026-12-26 16:16 [gpu] Release v0.9.1 hotfix  _(files: crates/larp-gpu/src/hudless.rs, crates/larp-gpu/src/pipeline/pc_build.rs, crates/larp-gpu/src/rr_frontdoor.rs, crates/larp-gpu/src/rrhit.rs …)_

## JaxeMaster/Jaxe — 97 new code commit(s) (compare)

- `142a052e69` 2026-12-23 19:56 [other] fix(input): keep Space as A at an aircraft pilot's controls  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `8146f1f3aa` 2026-12-25 05:09 [other] test(input): keep unit tests out of the player's data folder  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs)_
- `abc69955fb` 2026-12-25 05:22 [other] fix(input): keep a bindings.ini with bad lines and a copy of it  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `e02be56a53` 2026-12-25 05:22 [other] fix(input): keep environment overrides out of bindings.ini  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs)_
- `947a646cea` 2026-12-25 05:22 [other] fix(input): apply the button prompts chosen in F10  _(files: apps/jaxe/src/run.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `daa3085747` 2026-12-25 05:22 [other] fix(input): say that button icons follow a rebind at the next start  _(files: crates/jaxe-hle/src/settings/menu.rs)_
- `5eeac58d3d` 2026-12-25 05:22 [other] fix(input): rebind the pressed key on every keyboard layout  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/settings.rs …)_
- `5170ee800a` 2026-12-25 05:22 [other] fix(input): read swapped mouse buttons as the ones Windows reports  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `7a966f26e0` 2026-12-25 05:22 [other] fix(input): drop wheel notches scrolled outside of play  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/mousehook.rs)_
- `51d1799827` 2026-12-25 05:22 [other] fix(input): forget mouse buttons let go outside the window  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `6ab2c81a13` 2026-12-25 05:24 [other] fix(input): keep short presses until the game has read them  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `36efd846c0` 2026-12-25 05:24 [other] fix(input): let mouse buttons move, look and switch the camera  _(files: crates/jaxe-hle/src/firstperson.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs …)_
- `8cd7dc1f0b` 2026-12-25 05:24 [other] fix(input): keep a player's own Shift and Ctrl bindings in vehicles  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `96ad9862f6` 2026-12-25 05:24 [other] fix(input): press nothing in the game with Alt+Enter  _(files: crates/jaxe-hle/src/modules/gameinput.rs)_
- `1d248d5737` 2026-12-25 05:24 [other] fix(input): give a bound hotkey only the function the player chose  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/modules/lifecycle.rs, crates/jaxe-hle/src/mousehook.rs)_
- `7be3636b87` 2026-12-25 05:55 [other] fix(input): keep the default keys when a bad line names no control  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs)_
- `2fa8b60f22` 2026-12-25 07:06 [other] feat(launcher): open jaxe-launcher.exe when the release has it  _(files: tools/test_launcher_handover.ps1)_
- `26713ec174` 2026-12-25 18:58 [shader] Merge remote-tracking branch 'origin/main' into fix/restore-aircraft-space-action  _(files: apps/jaxe/build.rs, crates/jaxe-core/src/logging.rs, crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs …)_
- `b5b87bac75` 2026-12-25 19:12 [other] fix(input): don't pull a trigger with an aircraft-bound mouse button  _(files: crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `aec77d1106` 2026-12-25 20:36 [other] feat(input): fly the race drone with the mouse and WASD  _(files: crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/mousehook.rs)_
- `170a076766` 2026-12-25 20:43 [other] refactor(input): stop logging when the drone layout switches  _(files: crates/jaxe-hle/src/mousehook.rs)_
- `c815e98084` 2026-12-25 21:43 [other] fix(launcher): use CMD for Windows updates and shortcuts  _(files: tools/check_release_zip.py, tools/launcher-exe/README.md, tools/launcher-exe/build.ps1, tools/launcher-exe/launcher.cs …)_
- `20d20198eb` 2026-12-25 21:43 [other] fix(launcher): pause mod downloads after Windows blocks a file  _(files: tools/test_mod_catalog.ps1)_
- `72b8aaba83` 2026-12-25 21:53 [other] Merge pull request #694 from SovietBearz0r/fix/retire-launcher-exe  _(files: tools/check_release_zip.py, tools/launcher-exe/README.md, tools/launcher-exe/build.ps1, tools/launcher-exe/launcher.cs …)_
- `a94b6e2f40` 2026-12-25 21:54 [other] Merge pull request #695 from SovietBearz0r/fix/pause-blocked-mod-downloads  _(files: tools/test_mod_catalog.ps1)_
- `e1d77050a3` 2026-12-25 22:06 [other] fix(launcher): check VISE compatibility and deploy PandaMart v8  _(files: tools/test_auto_tune.ps1, tools/test_mod_catalog.ps1, tools/test_vise_menu_key.ps1)_
- `325e8ba78d` 2026-12-25 22:11 [other] fix(launcher): honor manual upscaler choices across TAA and F10 edits  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1)_
- `cac9c8a82c` 2026-12-25 22:11 [other] test(launcher): find the startup window after hide-on-play callbacks  _(files: tools/test_launcher_startup.ps1)_
- `478570ca2a` 2026-12-25 22:13 [other] fix(launcher): keep the Windows dispatcher running during Auto Tune  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1, tools/test_tune_logs.ps1)_
- `1b004e596f` 2026-12-25 22:15 [other] fix(launcher): stop multiplayer on locked VISE files and log deployed mod versions  _(files: tools/test_auto_tune.ps1, tools/test_mod_catalog.ps1)_
- `12eff3ef3f` 2026-12-25 22:20 [other] Merge pull request #697 from SovietBearz0r/fix/launcher-mod-compatibility  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1, tools/test_launcher_startup.ps1, tools/test_mod_catalog.ps1 …)_
- `282a1c0d03` 2026-12-25 22:36 [other] fix(shader): add targeted RDNA3 workarounds for LOD hangs  _(files: crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/mod.rs …)_
- `14b055ae82` 2026-12-25 22:46 [other] fix(shader): enable targeted LOD guards by default on RDNA3  _(files: crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/key_sources.rs, crates/jaxe-shader/tests/amd_lod.rs)_
- `65b7304dfe` 2026-12-25 22:51 [other] feat(release): add VirusTotal reports to patch notes  _(files: tools/scan_release.py, tools/scan_summary.ps1, tools/test_launcher_releases.ps1, tools/test_scan_release.py)_
- `4b61381758` 2026-12-25 22:53 [other] Merge pull request #701 from SovietBearz0r/feat/release-virus-scan  _(files: tools/scan_release.py, tools/scan_summary.ps1, tools/test_launcher_releases.ps1, tools/test_scan_release.py)_
- `5ce1deb105` 2026-12-25 23:02 [other] Merge pull request #698 from SovietBearz0r/fix/rdna3-lod-coverage  _(files: crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/mod.rs …)_
- `fa445cc69c` 2026-12-25 23:15 [other] fix(gpu): enable Polaris mesh pairing and repair legacy texture reads  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `2b1b67e2bf` 2026-12-25 23:18 [other] Merge pull request #702 from SovietBearz0r/fix/polaris-legacy-recording  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `7f45867a50` 2026-12-25 23:32 [other] Merge pull request #684 from xarty-develop/feat/drone-controls  _(files: crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/mousehook.rs)_
- `e5003e3dfa` 2026-12-26 00:07 [other] fix(launcher): require readiness before accepting a handover  _(files: tools/test_launcher_handover.ps1)_
- `6c097acefe` 2026-12-26 00:16 [other] fix(input): keep physical F10 keys distinct across reloads  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/prompts.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs …)_
- `0d33699777` 2026-12-26 00:17 [other] fix(input): merge main and preserve the drone controls  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `f4ce5e3200` 2026-12-26 00:54 [other] fix(launcher): remove Spotify Radio from Windows packages  _(files: tools/check_release_zip.py, tools/test_launcher_turkish.ps1, tools/test_mod_catalog.ps1, tools/test_release_zip.py)_
- `c46982a63e` 2026-12-26 00:57 [other] Merge pull request #707 from SovietBearz0r/fix/remove-bundled-spotify  _(files: tools/check_release_zip.py, tools/test_launcher_turkish.ps1, tools/test_mod_catalog.ps1, tools/test_release_zip.py)_
- `9a05b883cc` 2026-12-26 01:13 [other] fix(launcher): preserve Windows download markers on startup and updates  _(files: tools/test_launcher_compile.ps1, tools/test_launcher_markers.ps1)_
- `cac8368128` 2026-12-26 01:16 [other] Merge pull request #712 from SovietBearz0r/fix/preserve-download-markers  _(files: tools/test_launcher_compile.ps1, tools/test_launcher_markers.ps1)_
- `e4e5b0d0c7` 2026-12-26 01:22 [other] fix(release): keep VirusTotal checks and allow documented false positives  _(files: crates/jaxe-gpu/src/shader_cache.rs, tools/check_release_zip.py, tools/scan_release.py, tools/test_release_zip.py …)_
- `421b8506a7` 2026-12-26 05:17 [other] chore(launcher): merge main to retain CMD updates and download markers  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `ac3ccaf57d` 2026-12-26 05:20 [other] fix(launcher): preserve Windows download markers during handover  _(files: tools/test_launcher_handover.ps1)_
- `2a833f3617` 2026-12-26 09:09 [other] test(launcher): load the split WPF helpers for the ReBAR check  _(files: tools/test_rebar_launcher.ps1)_
- `35ddc80ade` 2026-12-26 09:09 [other] test(launcher): load the mod catalog in the lens effects fixture  _(files: tools/test_lens_effects.ps1)_
- `8e21b10add` 2026-12-26 09:09 [other] fix(launcher): repair missing RX 6000 shaders before launch  _(files: tools/test_flicker_launcher.ps1, tools/test_launcher_turkish.ps1, tools/test_lens_effects.ps1, tools/test_rx6000_auto.ps1)_
- `911b0632da` 2026-12-26 09:09 [other] fix(launcher): keep F10 texture distance and local shadow choices  _(files: tools/test_rx6000_auto.ps1)_
- `1c3c93e9b3` 2026-12-26 09:09 [other] docs(controls): explain the mechanic rev gauge in the launcher  _(files: tools/test_launcher_turkish.ps1)_
- `1d19bfe6b1` 2026-12-26 09:09 [other] fix(launcher): report 32-bit images and full cache drives on exit  _(files: tools/test_crash_prompt.ps1)_
- `a11a5efbce` 2026-12-26 09:13 [other] Merge pull request #725 from SovietBearz0r/fix/windows-launcher-quick-fixes  _(files: tools/test_crash_prompt.ps1, tools/test_flicker_launcher.ps1, tools/test_launcher_turkish.ps1, tools/test_lens_effects.ps1 …)_
- `08dc8a47a3` 2026-12-26 09:18 [other] perf(formats): add AVX2 256-byte micro-tile detiling for thin RDNA2 textures  _(files: crates/jaxe-formats/examples/texture_layout_bench.rs, crates/jaxe-formats/src/texture.rs, crates/jaxe-formats/src/texture/avx2.rs)_
- `432eab6728` 2026-12-26 09:18 [other] fix(formats): detile partial micro-tile edges via stack-buffered AVX2 kernels  _(files: crates/jaxe-formats/examples/texture_layout_bench.rs, crates/jaxe-formats/src/texture.rs, crates/jaxe-formats/src/texture/avx2.rs)_
- `b170d1ba1a` 2026-12-26 09:18 [other] perf(formats): short-circuit linear detile before AVX2 eligibility check  _(files: crates/jaxe-formats/examples/texture_layout_bench.rs, crates/jaxe-formats/src/texture.rs)_
- `0bd93f367c` 2026-12-26 10:02 [other] feat(controls): add save labels, FOV and F8 feedback and fix pause quit  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/screenshot.rs …)_
- `dabe9462ba` 2026-12-26 10:13 [other] feat(controls): enable native save labels by default  _(files: crates/jaxe-hle/src/settings/menu/native_labels.rs)_
- `8ac403dc0c` 2026-12-26 10:23 [other] Merge pull request #727 from SovietBearz0r/feat/ingame-controls  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/screenshot.rs …)_
- `34babacb37` 2026-12-26 10:24 [other] fix(loader): defer loading batches after a failed slot wait  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs)_
- `88fc2d2f68` 2026-12-26 10:33 [other] Merge remote-tracking branch 'origin/main' into fix/loading-stream-backpressure  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/screenshot.rs …)_
- `deb6610160` 2026-12-26 10:36 [other] fix(loader): keep loading wait calls and returns balanced  _(files: apps/jaxe/src/hooks/loading_stream.rs, crates/jaxe-loader/src/detour.rs, crates/jaxe-loader/src/lib.rs)_
- `1ca2d01704` 2026-12-26 11:04 [other] Merge pull request #728 from SovietBearz0r/fix/loading-stream-backpressure  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `36f3dbb7a1` 2026-12-26 11:09 [other] fix(input): integrate the pilot controls with race drone bindings  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `fde0f1f326` 2026-12-26 11:11 [other] fix(launcher): retire stale launchers on classic-only updates  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `89aed41aaa` 2026-12-26 11:14 [other] Merge pull request #683 from sak0a/feat/launcher-handover  _(files: tools/test_launcher_handover.ps1, tools/test_launcher_releases.ps1)_
- `85f77fe7fa` 2026-12-26 11:15 [other] Merge pull request #614 from xarty-develop/fix/restore-aircraft-space-action  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `b628e830a2` 2026-12-26 11:18 [other] fix(input): keep pilot remaps and expire delayed taps on time  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `f5cb9e8796` 2026-12-26 11:24 [other] Merge pull request #682 from sak0a/fix/keyboard-input-and-bindings  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/prompts.rs, crates/jaxe-hle/src/firstperson.rs, crates/jaxe-hle/src/modules/gameinput.rs …)_
- `3d75b7e0eb` 2026-12-26 12:23 [other] perf(formats): batch packed linear rows and bypass sub-tile AVX2 setup  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/loading_stream.rs, apps/jaxe/src/run.rs, crates/jaxe-formats/examples/texture_layout_bench.rs …)_
- `7e9ac306a1` 2026-12-26 13:47 [other] Merge pull request #604 from Zalthor/perf/avx2-microtile-detile  _(files: crates/jaxe-formats/examples/texture_layout_bench.rs, crates/jaxe-formats/src/texture.rs, crates/jaxe-formats/src/texture/avx2.rs, crates/jaxe-gpu/src/work.rs)_
- `c11aec238f` 2026-12-26 15:30 [other] perf(gpu): add opt-in compact records for indexed draws  _(files: crates/jaxe-gpu/src/list.rs, crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/list/noted/mesh_pair.rs, crates/jaxe-gpu/src/perf_flags.rs)_
- `02eeda6c84` 2026-12-26 15:32 [other] Merge pull request #741 from JaxeMaster/perf/compact-indexed-draws  _(files: crates/jaxe-gpu/src/list.rs, crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/list/noted/mesh_pair.rs, crates/jaxe-gpu/src/perf_flags.rs)_
- `28bf920faa` 2026-12-26 15:34 [other] perf(gpu): enable compact indexed draws by default  _(files: crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/perf_flags.rs)_
- `32e4693eec` 2026-12-26 15:34 [other] Merge pull request #742 from JaxeMaster/perf/compact-indexed-default  _(files: crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/perf_flags.rs)_
- `755440605e` 2026-12-26 18:36 [other] feat(gpu): enable RDNA1 compatibility and automatic RX 5000 profiles  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `6ffc043e93` 2026-12-26 18:42 [other] Merge pull request #745 from SovietBearz0r/feat/rdna1-compat  _(files: crates/jaxe-gpu/src/barriers/legacy.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/mesh_pair.rs, crates/jaxe-gpu/src/host.rs …)_
- `e249db2091` 2026-12-26 22:08 [other] perf(gpu): start card buffer heaps at 8 MiB by default  _(files: crates/jaxe-gpu/src/heaps.rs)_
- `65a4d4d49e` 2026-12-26 22:23 [other] feat(gpu): record native draws with workers and tune RX 5000 meshes  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/native_render.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/lib.rs …)_
- `3bfe57b16f` 2026-12-26 22:33 [other] feat(tools): summarize frame times by flyby leg  _(files: tools/flyby_legs.py, tools/test_flyby_legs.py)_
- `ea3b3ffba4` 2026-12-26 22:33 [other] feat(gpu): profile command traffic and submission waits on request  _(files: crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/list/noted/profile.rs, crates/jaxe-gpu/src/perf_flags.rs)_
- `471ac09766` 2026-12-26 22:33 [other] feat(gpu): allow separate feed heap and UAV priority trials  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/residency.rs)_
- `3531bb03a0` 2026-12-26 22:33 [other] feat(gpu): allow eligible barrier lists to share a prelude  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/host.rs)_
- `e9e53be3b7` 2026-12-26 22:33 [other] feat(gpu): add optional recent pipeline ordering for resumed play  _(files: crates/jaxe-gpu/src/pipeline/blobs.rs, crates/jaxe-gpu/src/pipeline/make.rs, crates/jaxe-gpu/src/pipeline/warm.rs, tools/test_frame_work.py …)_
- `595039cfef` 2026-12-26 22:34 [other] refactor(gpu): keep barrier reporting separate from list reports  _(files: crates/jaxe-gpu/src/host.rs)_
- `22aee9e652` 2026-12-26 22:42 [other] Merge pull request #756 from JaxeMaster/feat/native-draw-recording  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/native_render.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/lib.rs …)_
- `1f46f95617` 2026-12-26 22:43 [other] Merge pull request #757 from JaxeMaster/feat/graphics-experiments  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/list/noted.rs, crates/jaxe-gpu/src/list/noted/profile.rs …)_
- `6fa3d3b95e` 2026-12-26 22:44 [other] Merge pull request #754 from JaxeMaster/perf/smaller-card-buffer-heaps  _(files: crates/jaxe-gpu/src/heaps.rs)_
- `32866c1443` 2026-12-27 05:17 [other] test(logs): keep every line and plain text in the log tests  _(files: crates/jaxe-gpu/src/host/hitches.rs, crates/jaxe-hle/src/modules/gameinput.rs)_
- `984fe6abe5` 2026-12-27 05:17 [other] test(gpu): ask for the motion filter by name in its shader pack test  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `9257e6600b` 2026-12-27 05:25 [other] fix(build): let debug and release builds run at the same time  _(files: apps/jaxe/build.rs)_
- `4bf8bfcd1f` 2026-12-27 06:36 [other] fix(runtime): reduce stall risks and identify watchdog exits (#770)  _(files: crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/host.rs …)_
- `0e4ef8b153` 2026-12-27 06:44 [other] Merge pull request #768 from E1kka/test/clean-checkout-failures  _(files: crates/jaxe-gpu/src/host/hitches.rs, crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-hle/src/modules/gameinput.rs)_
- `5a9f7e722f` 2026-12-27 06:45 [other] Merge pull request #769 from E1kka/fix/shader-build-lock  _(files: apps/jaxe/build.rs)_

## gabztoo/LumeGX-RDNA1 — 58 new code commit(s) (compare)

- `9828f6fc74` 2026-12-25 19:42 [core] MVFG: less breaking up in fast turns and motion, and a frame recorder  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgshots.rs, crates/larp-gpu/src/lib.rs …)_
- `5a21395f0e` 2026-12-25 19:44 [core] Merge pull request #312 from gabztoo/mvfg-fast-turns  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgshots.rs, crates/larp-gpu/src/lib.rs …)_
- `840ec0b8c1` 2026-12-26 01:54 [gpu] Bounce light: read the frame before, and count only ways through a window  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/lampterm.rs, crates/larp-gpu/src/screenprobes/switch/tests.rs …)_
- `76818fdb3c` 2026-12-26 01:54 [gpu] MVFG: less ghosting and fewer specks, no near-repeats on Auto 30  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgrate.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `d275c9bcda` 2026-12-26 01:54 [gpu] Water reflections: clear the texture the filter read, not another one  _(files: crates/larp-gpu/src/ambient.rs)_
- `8cf0e7cdc7` 2026-12-26 02:05 [gpu] Merge pull request #317 from gabztoo/bounce-light-frame  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/lampterm.rs, crates/larp-gpu/src/screenprobes/switch/tests.rs …)_
- `5ad8d558f5` 2026-12-26 02:05 [gpu] Merge pull request #315 from gabztoo/mvfg-less-ghosting  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgrate.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `a72a176f06` 2026-12-26 02:05 [gpu] Merge pull request #316 from gabztoo/water-reflection-clear  _(files: crates/larp-gpu/src/ambient.rs)_
- `72e1d6ab60` 2026-12-26 11:45 [core] Trees far off: no more grid of dots when they fade under FSR and DLSS  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs)_
- `56a60e6a36` 2026-12-26 11:52 [core] Merge pull request #320 from gabztoo/tree-fade-dots  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs)_
- `b09de7f81a` 2026-12-26 11:57 [gpu] Bounce light: old light no longer stays after a time skip or past its time  _(files: crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes_kept.hlsli)_
- `7a145642f4` 2026-12-26 11:59 [gpu] Merge pull request #321 from gabztoo/lighting-stale-light  _(files: crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes_kept.hlsli)_
- `e03fdb6bd4` 2026-12-26 19:17 [gpu] Frame generation: fewer black flickers on the road, window dirt stays on the glass; FSR: no dark dots left on the sky  _(files: crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `75347aaf53` 2026-12-26 19:18 [gpu] Merge pull request #323 from gabztoo/mvfg-flicker  _(files: crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `bb678f6141` 2026-12-26 19:23 [gpu] Render targets rank below the shared pool on small cards, so that a new pool finds room on the card  _(files: crates/larp-gpu/src/resource.rs)_
- `961ec14830` 2026-12-26 19:23 [gpu] Shader translator: shorter light walks, less for pixels that are gone, and reads that stay in bounds  _(files: crates/larp-gpu/src/asbuffer.rs, crates/larp-gpu/src/byteviews.rs, crates/larp-gpu/src/halves.rs, crates/larp-gpu/src/packbc_tests.rs …)_
- `8535d79497` 2026-12-26 19:23 [gpu] New light in rooms and in the streets near by, on cards without ray tracing (LARP_LIGHT_RAYS)  _(files: crates/larp-gpu/src/lightset.rs, crates/larp-gpu/src/screenprobes/cloth.rs, crates/larp-gpu/src/screenprobes/rays.rs, crates/larp-gpu/src/screenprobes/rays/ease.rs …)_
- `c82a48f03b` 2026-12-26 19:23 [gpu] The scene for ray tracing is written down only where something reads it  _(files: apps/larp/src/rtbooks.rs, crates/larp-gpu/src/rt.rs, crates/larp-gpu/src/rtbooks.rs, crates/larp-gpu/src/rthold.rs)_
- `41b0c02e22` 2026-12-26 19:23 [gpu] Light without ray tracing: lamps by the room they fill, mirrors, and less work for the same picture  _(files: apps/larp/src/cascadeturns.rs, apps/larp/src/lampmaps.rs, crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/ambient/whole.rs …)_
- `634b8a63c7` 2026-12-26 19:23 [gpu] Memory of the card: targets below the shared pool on small cards, uploaded and written data shared  _(files: apps/larp/src/heap_events.rs, apps/larp/src/heap_events/pages.rs, apps/larp/src/heap_events/pages/tests.rs, crates/larp-gpu/d3d12ma/shim.cpp …)_
- `57df7f46a6` 2026-12-26 19:23 [gpu] Never two frame generators at once, and what the player sees of the frame rate  _(files: crates/larp-gpu/src/amdgen.rs, crates/larp-gpu/src/antilag.rs, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/dlss/ahead.rs …)_
- `371424f5a5` 2026-12-26 19:23 [gpu] A lost card: known places are done another way after a loss, and the report says more  _(files: crates/larp-gpu/src/aftermath.rs, crates/larp-gpu/src/cardmarks.rs, crates/larp-gpu/src/cardzones.rs, crates/larp-gpu/src/descriptor/host/pictures.rs …)_
- `33b255a09b` 2026-12-26 19:23 [gpu] Processor: phases in the order of their length, less work for each draw, and records of slow frames  _(files: apps/larp/src/phaseorder.rs, crates/larp-gpu/build.rs, crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/caps.rs …)_
- `6eead3a86d` 2026-12-26 19:23 [core] Keys and mouse: the mouse over Remote Desktop, the camera in vehicles, and native keys to try  _(files: crates/larp-formats/src/abc.rs, crates/larp-formats/src/gfx.rs, crates/larp-formats/src/lib.rs, crates/larp-game/src/hooks.rs …)_
- `a5dc85c0fc` 2026-12-26 19:23 [core] Crash records: the first fault is written before anything that can fail  _(files: apps/larp/src/hooks.rs, apps/larp/src/main.rs, apps/larp/src/run.rs, crates/larp-core/Cargo.toml …)_
- `619d40b2d0` 2026-12-26 19:23 [hle] F10: what the chosen generator makes, Windows' question on a thread of its own, and plainer texts  _(files: crates/larp-hle/Cargo.toml, crates/larp-hle/src/lib.rs, crates/larp-hle/src/modules/d3d12x.rs, crates/larp-hle/src/modules/lifecycle.rs …)_
- `a2774b9fda` 2026-12-26 19:23 [other] Launcher: the age of the AMD driver, cards that are too old, and how a session ended  _(files: apps/larp-launcher/src/drivers.rs, apps/larp-launcher/src/gamefiles.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/main.rs …)_
- `5415b0e95c` 2026-12-26 19:23 [gpu] Rooms with our rays: the light no longer swings while the camera turns, and a lamp's switch is told by the walls' own light  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/histfill.rs, crates/larp-gpu/src/screenprobes/rays.rs, crates/larp-gpu/src/screenprobes/switch.rs …)_
- `5d54c502e6` 2026-12-26 19:23 [gpu] Simple lighting: long halls are lit more evenly  _(files: crates/larp-gpu/src/screenprobes/simple.rs, crates/larp-gpu/src/screenprobes/simple/street/rooms.rs, crates/larp-gpu/src/screenprobes_kept.hlsli)_
- `6d18e36fdb` 2026-12-26 19:23 [gpu] Test: the large grid's test takes its turn on the software device  _(files: crates/larp-gpu/src/screenprobes/largegrid.rs)_
- `e2ea89ec2f` 2026-12-26 19:23 [gpu] Test: a read of a place in the air is good in every case  _(files: crates/larp-gpu/src/rootreads.rs)_
- `5f5d3e833d` 2026-12-26 19:23 [gpu] Simple lighting: windows seen from a room by day burn out less, and their frames are lit as the room (LARP_SIMPLE_GLARE=0 goes back)  _(files: crates/larp-gpu/src/exposure.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/simple.rs, crates/larp-gpu/src/screenprobes/simple/glare.rs …)_
- `e7681c656a` 2026-12-26 19:23 [gpu] Test: the card checks the reads of the openings  _(files: crates/larp-gpu/src/rootreads.rs)_
- `ab5455c433` 2026-12-26 19:23 [other] The old start scripts are gone: the launcher starts the game, also from a build of one's own  _(files: apps/larp-launcher/src/paths.rs)_
- `8a96cd4e8d` 2026-12-26 19:23 [gpu] MVFG makes no pictures while the player looks through a scope, by the game's own word for it (LARP_MVFG_SCOPE=1 goes back)  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgscope.rs, crates/larp-gpu/src/lib.rs)_
- `999c99d292` 2026-12-26 19:48 [gpu] Reverts #323 for 1.0.15  _(files: crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/mvfg.hlsl)_
- `3719774b93` 2026-12-26 20:08 [other] larp-net: a download and a small text from named hosts only, redirects followed one by one, with a size limit  _(files: crates/larp-net/src/lib.rs)_
- `62d9d6c407` 2026-12-26 20:50 [other] Launcher: RDNative (experimental driver) for RX 5000 cards, a download with one switch, off until it is chosen; its logs go with the others  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/main.rs, apps/larp-launcher/src/paths.rs …)_
- `8d5293fc9d` 2026-12-26 21:06 [core] Merge pull request #326 from gabztoo/lumegx-1.0.15  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/drivers.rs, apps/larp-launcher/src/gamefiles.rs, apps/larp-launcher/src/interior.rs …)_
- `4b026b792e` 2026-12-27 06:19 [gpu] Fixes: a deadlock when a thread faults in its own read, a missing barrier in the exposure pass, and the streaming pool's count  _(files: apps/larp/src/mips.rs, crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/host.rs …)_
- `d885eda9b6` 2026-12-27 06:19 [gpu] The frame capture on F11 is removed  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgshots.rs, crates/larp-gpu/src/lib.rs)_
- `9db931069e` 2026-12-27 06:19 [gpu] Frame generation: a pick in the F10 menu no longer starts ours beside OptiScaler's, and a rate changed in the middle of a frame is safe  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/optiscaler.rs, crates/larp-hle/src/settings/look.rs)_
- `24704059b9` 2026-12-27 06:19 [gpu] Pipelines: after a driver change, the few tried at the start decide whether its compiled shaders are gone  _(files: crates/larp-gpu/src/pipeline/lost.rs, crates/larp-gpu/src/pipeline/make.rs)_
- `001585e313` 2026-12-27 06:19 [hle] Controls: bindings.ini's movement, look and trigger keys count  _(files: crates/larp-hle/src/modules/gameinput/mnk.rs)_
- `37d57d3a5b` 2026-12-27 06:19 [gpu] Water outdoors keeps the sky it reflects without ray tracing (LARP_WATER_REFLECTIONS=0 goes back)  _(files: crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes_sky.rs)_
- `069eda8ec9` 2026-12-27 06:19 [gpu] Processor: a descriptor table filled for one draw is bound in one flat pass (LARP_TABLE_FLAT=0 goes back)  _(files: crates/larp-gpu/src/access.rs, crates/larp-gpu/src/bufobj.rs, crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/descriptor/host.rs …)_
- `884cde2d90` 2026-12-27 06:19 [gpu] Processor: half the bookkeeping for the view slots of streamed textures (LARP_SLOT_BOOKS=0 goes back)  _(files: crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/freedtex.rs, crates/larp-gpu/src/resource.rs, crates/larp-gpu/src/stutter.rs …)_
- `b0a23a7270` 2026-12-27 06:19 [gpu] Frame rate: a cap picked in the F10 menu holds at once; even steps at the cap, to try (LARP_FRAME_PACER=1, off)  _(files: crates/larp-gpu/src/frame.rs, crates/larp-gpu/src/frame/pace.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/shown.rs)_
- `91d318d495` 2026-12-27 06:19 [gpu] RX 5000: the light under skin and the distant windows' glow have a bound of their own (LARP_SKIN_LIST_BOUND=0 goes back)  _(files: crates/larp-gpu/src/cardmarks.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/indirect.rs, crates/larp-gpu/src/pipeline/host.rs …)_
- `74c43f5a39` 2026-12-27 06:19 [gpu] Light in rooms: they reflect their own light by night, a smaller store, and lamps that rest (LARP_NIGHT_REFLECTIONS, LARP_LIGHT_STORE, LARP_LAMP_REST;  _(files: crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/lean.rs, crates/larp-gpu/src/screenprobes/street.rs …)_
- `e45af446f1` 2026-12-27 06:19 [hle] Storage: the game's packed data is unpacked by libdeflate (LARP_LIBDEFLATE=0 goes back)  _(files: crates/larp-hle/Cargo.toml, crates/larp-hle/src/modules/dstorage.rs, crates/larp-hle/src/modules/dstorage/deflate.rs, crates/larp-hle/src/modules/dstorage/stats.rs …)_
- `0c6566cf81` 2026-12-27 06:19 [gpu] A lost card: a batch of mesh records names its programs in the marks (LARP_MESH_BATCH_NAMES=0 goes back)  _(files: crates/larp-gpu/src/cardmarks.rs, crates/larp-gpu/src/cardzones.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/draw/once_tests.rs)_
- `7c990c2dd6` 2026-12-27 06:19 [gpu] A present waits, 100 ms at most, until the game has written the data its frame's lists wait for (LARP_PRESENT_HOLD=0 goes back)  _(files: crates/larp-gpu/src/list.rs, crates/larp-gpu/src/queue.rs)_
- `78ca2a9cf7` 2026-12-27 06:19 [hle] Mouse: it comes back when a plugin or an overlay has taken it (LARP_MOUSE_WATCH=0 goes back)  _(files: crates/larp-hle/Cargo.toml, crates/larp-hle/src/modules/gameinput/mnk.rs, crates/larp-hle/src/modules/gameinput/mouse.rs, crates/larp-hle/src/modules/gameinput/rawmouse.rs …)_
- `ece0fa6589` 2026-12-27 06:19 [hle] Sound: less work to decode XMA, with the same samples (LARP_XMA_SIMD, LARP_XMA_ACTIVE, LARP_XMA_SCRATCH; 0 goes back)  _(files: crates/larp-formats/src/xma.rs, crates/larp-hle/src/modules/audio.rs)_
- `04503733d6` 2026-12-27 06:19 [hle] Sound: what a cache of short Opus clips would save can be counted, nothing is cached (LARP_OPUS_REUSE_STATS=1, off)  _(files: crates/larp-formats/src/xma.rs, crates/larp-hle/src/modules/apu.rs, crates/larp-hle/src/modules/apu/reuse.rs, crates/larp-hle/src/modules/audio.rs)_
- `7336421818` 2026-12-27 06:19 [gpu] Simple lighting: one settled level for a room, so that the light of windows no longer builds up as the camera turns (LARP_SIMPLE_ROOM=0 goes back)  _(files: crates/larp-gpu/src/screenprobes/simple.rs, crates/larp-gpu/src/screenprobes/simple/glare.rs, crates/larp-gpu/src/screenprobes/simple/room.rs, crates/larp-gpu/src/screenprobes/simple/street.rs …)_
- `c3c5bb1cd3` 2026-12-27 06:24 [gpu] Merge pull request #337 from gabztoo/lumegx-1.0.16  _(files: apps/larp/src/mips.rs, crates/larp-formats/src/xma.rs, crates/larp-gpu/src/access.rs, crates/larp-gpu/src/ambient.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 1 new code commit(s) (compare)

- `bd0c680811` 2026-12-26 06:24 [gpu] Less work and less idle time on the card: sun shadows, hand-written programs, free copies  _(files: apps/larp/build.rs, crates/larp-gpu/src/allocators.rs, crates/larp-gpu/src/buscopies.rs, crates/larp-gpu/src/cardzones.rs …)_

## apxllxz/Aetos — 5 new code commit(s) (compare)

- `5e36e7b84f` 2026-12-26 01:30 [hle] audio: overlap-save convolution and simulated post-processing  _(files: crates/larp-hle/src/modules/dsp.rs)_
- `562e3c3bb9` 2026-12-26 01:39 [other] release: Aetos 1.9.25 — restore phone/radio DSP effects without crackle  _(files: tools/dist/launcher.cmd, tools/launcher.ps1)_
- `08f04c4a4e` 2026-12-26 21:29 [other] fix(launcher): preserve UTF-8 BOM and self-heal mojibake UI text  _(files: tools/dist/launcher.cmd, tools/launcher.ps1)_
- `069af64e10` 2026-12-26 23:50 [other] feat(native): integrate Tequila System 3 as opt-in native PC renderer  _(files: tools/dist/bin/launch.ps1, tools/launcher.ps1, tools/package-release.ps1)_
- `61f0ea8e20` 2026-12-27 00:29 [other] fix(native): keep Aetos identity and F9/F10 in native mode; restore Classic  _(files: tools/dist/bin/aetos-companion.ps1, tools/dist/bin/launch.ps1, tools/launcher.ps1)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `207a096cdf` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `5a9f7e722f` |
| VictoryX-dev/Revive | `629f4dd08f` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `c3c5bb1cd3` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `784a559540` |
| apxllxz/Aetos | `61f0ea8e20` |

