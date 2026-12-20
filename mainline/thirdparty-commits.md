# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-20T06:15:39Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## VGLALALA/vodka-rdna — 1 new code commit(s) (compare)

- `88afe4a5f8` 2026-12-20 01:05 [core] XeSS: experimental 6x frame generation (#411)  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/xefg.rs, crates/larp-gpu/src/xepacing.rs …)_

## JaxeMaster/Jaxe — 37 new code commit(s) (compare)

- `dc2f985e3a` 2026-12-19 18:36 [shader] fix(shaders): read triangle records only after a committed hit  _(files: shaders/replace/306e8053bb5c7b83.compute.hlsl, shaders/replace/36f04a4ed0ad1d9b.compute.hlsl, shaders/replace/3adb6fc86da11a5b.compute.hlsl, shaders/replace/3d121c93c7f9a057.compute.hlsl …)_
- `c4e5cbdb7a` 2026-12-19 18:36 [shader] fix(shaders): classify Full shadow tiles across both Wave32 halves  _(files: shaders/replace/07c93bfb77fecebb.compute.hlsl, shaders/replace/shadow_tile.hlsli, tools/test_shadow_tile.hlsl)_
- `05b6a42c29` 2026-12-19 18:36 [other] fix(gpu): load compatible ray and shadow updates on RX 6000 Auto  _(files: crates/jaxe-gpu/src/shader_replace.rs)_
- `ee1edaa410` 2026-12-19 18:36 [other] fix(shader): fit wide mesh outputs without dropping vertices  _(files: crates/jaxe-shader/src/emit/host.rs, crates/jaxe-shader/src/emit/lower.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/tests/mesh_outputs.rs)_
- `60c3249ae0` 2026-12-19 18:37 [other] feat(hud): show Ryzen CPU temperature in F9 and run logs  _(files: crates/jaxe-gpu/src/overlay/temperature.rs, crates/jaxe-gpu/src/overlay/threads.rs, tools/ryzen-temp.cpp)_
- `345a35f2bf` 2026-12-19 18:50 [other] feat(hud): read Adrenalin CPU temperatures without an elevated helper  _(files: crates/jaxe-gpu/src/overlay/temperature.rs, crates/jaxe-gpu/src/overlay/temperature/adrenalin.rs, crates/jaxe-gpu/src/overlay/threads.rs, tools/ryzen-temp.cpp)_
- `19392da981` 2026-12-19 20:17 [other] fix(launcher): keep the GPU hang reason and stopped draw in reports  _(files: tools/test_report_bundle.ps1)_
- `e758b81ca2` 2026-12-19 20:19 [other] fix(gpu): add an opt-in barrier for cable mesh hangs  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, tools/test_rx6000_auto.ps1)_
- `9f6504ecdd` 2026-12-19 20:44 [other] fix(gpu): clear stale XeSS frame multipliers on plain presents  _(files: crates/jaxe-gpu/src/xefg.rs)_
- `9ebc3c8c97` 2026-12-19 20:45 [other] fix(gpu): refuse FSR generation contexts on a removed device  _(files: crates/jaxe-gpu/src/fsrfg.rs)_
- `0171081464` 2026-12-19 20:45 [other] fix(gpu): detach the AMD generation proxy after a failed frame  _(files: crates/jaxe-gpu/src/dlssfg.rs)_
- `8cfb2d5e80` 2026-12-19 20:55 [other] fix(launcher): keep SDL active for paired-only DualSense pads  _(files: tools/test_launcher_responsiveness.ps1)_
- `7cae10ef46` 2026-12-19 21:50 [other] feat(graphics): add full-resolution glass and water reflections  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/reflections.rs, crates/jaxe-hle/src/settings.rs …)_
- `147c9b282b` 2026-12-19 21:51 [other] fix(saves): load linked versions and preserve their targets on update  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `492abaa927` 2026-12-19 22:16 [other] fix(launcher): show the active AMD-NR preset and keep custom values  _(files: tools/test_native_mochi_ui.ps1)_
- `780eeb68a1` 2026-12-19 22:16 [other] fix(launcher): keep setup callbacks from writing to OptiScaler.ini  _(files: tools/test_amdnr_launcher.ps1, tools/test_launcher_startup.ps1)_
- `d990b5f027` 2026-12-19 22:33 [other] fix(gpu): order Radeon lighting counter writes and readbacks  _(files: crates/jaxe-gpu/src/lighting_probe/guard.rs)_
- `aa0f946691` 2026-12-19 22:57 [other] fix(launcher): skip first-run setup when startup screens are disabled  _(files: crates/jaxe-hle/src/modules/xgamesave.rs, crates/jaxe-hle/src/modules/xgamesave/startup.rs, tools/test_auto_tune.ps1, tools/test_launcher_startup.ps1 …)_
- `8a05949793` 2026-12-19 23:05 [other] fix(launcher): align automatic profiles and preserve existing setups  _(files: tools/test-xefg.ps1, tools/test_auto_profile.ps1, tools/test_auto_tune.ps1, tools/test_launcher_startup.ps1 …)_
- `feac0ab3c0` 2026-12-19 23:07 [other] feat(mods): add F5 quicksave and F6 quickload and move VISE to Insert  _(files: tools/check_release_zip.py, tools/quicksave/README.md, tools/quicksave/build.ps1, tools/quicksave/quicksave.patch …)_
- `2146cfd235` 2026-12-19 23:15 [other] fix(graphics): select the full reflection filters with Ultra  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-gpu/src/lighting.rs, crates/jaxe-hle/src/reflections.rs …)_
- `994c980809` 2026-12-19 23:15 [other] fix(settings): show High GI while Ultra reflections are active  _(files: crates/jaxe-hle/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs, tools/test_lens_effects.ps1)_
- `e889ca2ccc` 2026-12-19 23:28 [shader] Merge pull request #346 from JaxeMaster/fix/radeon-shader-guards  _(files: crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-shader/src/emit/host.rs, crates/jaxe-shader/src/emit/lower.rs, crates/jaxe-shader/src/emit/mod.rs …)_
- `fec347b26d` 2026-12-19 23:29 [other] Merge pull request #347 from JaxeMaster/feat/ryzen-cpu-temperature  _(files: crates/jaxe-gpu/src/overlay/temperature.rs, crates/jaxe-gpu/src/overlay/temperature/adrenalin.rs, crates/jaxe-gpu/src/overlay/threads.rs)_
- `24eaed16a7` 2026-12-19 23:29 [other] Merge pull request #351 from JaxeMaster/fix/gpu-hang-reports  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, tools/test_report_bundle.ps1, tools/test_rx6000_auto.ps1)_
- `8a005a058a` 2026-12-19 23:29 [other] Merge pull request #352 from JaxeMaster/fix/frame-generation-fallback  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/fsrfg.rs, crates/jaxe-gpu/src/xefg.rs)_
- `e9e6b69952` 2026-12-19 23:29 [other] Merge pull request #353 from JaxeMaster/fix/dualsense-detection  _(files: tools/test_launcher_responsiveness.ps1)_
- `9e8735ac5d` 2026-12-19 23:29 [other] Merge pull request #355 from JaxeMaster/feat/glass-water-reflections  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/lighting.rs …)_
- `1be48c5d6d` 2026-12-19 23:29 [other] Merge pull request #356 from JaxeMaster/fix/linked-save-versions  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `d537c915ec` 2026-12-19 23:29 [other] Merge pull request #359 from JaxeMaster/fix/lighting-counter-copies  _(files: crates/jaxe-gpu/src/lighting_probe/guard.rs)_
- `965c5005d0` 2026-12-19 23:30 [other] Merge pull request #362 from JaxeMaster/feat/story-quicksave  _(files: tools/check_release_zip.py, tools/quicksave/README.md, tools/quicksave/build.ps1, tools/quicksave/quicksave.patch …)_
- `856b49003f` 2026-12-19 23:30 [shader] fix(launcher): preserve Ultra and AMD-NR overrides together  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `12c01e9036` 2026-12-19 23:30 [other] Merge pull request #357 from JaxeMaster/fix/amdnr-settings  _(files: tools/test_amdnr_launcher.ps1, tools/test_launcher_startup.ps1, tools/test_native_mochi_ui.ps1)_
- `982cb7a12d` 2026-12-19 23:30 [shader] fix(saves): keep startup defaults and linked versions read-only  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `c469cec62d` 2026-12-19 23:31 [other] Merge pull request #360 from JaxeMaster/fix/skip-first-run-setup  _(files: crates/jaxe-hle/src/modules/xgamesave.rs, crates/jaxe-hle/src/modules/xgamesave/startup.rs, tools/test_auto_tune.ps1, tools/test_launcher_startup.ps1 …)_
- `c0e57a62d5` 2026-12-19 23:31 [shader] fix(launcher): keep updated automatic profiles opt-in  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `3642c22d75` 2026-12-19 23:31 [other] Merge pull request #361 from SovietBearz0r/fix/launcher-automatic-profiles  _(files: tools/test-xefg.ps1, tools/test_auto_profile.ps1, tools/test_auto_tune.ps1, tools/test_launcher_startup.ps1 …)_

## apxllxz/Aetos — 2 new code commit(s) (compare)

- `fdcd52ba40` 2026-12-19 20:18 [gpu] release: Aetos 1.9.8 — VRAM guard escalation and larger XMA lead buffer  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-hle/src/modules/audio.rs, tools/launcher.ps1)_
- `afc0881be6` 2026-12-19 22:00 [gpu] release: Aetos 1.9.9 early copy uploads and lighter launcher tracing  _(files: crates/larp-gpu/src/host.rs, crates/larp-gpu/src/perf_flags.rs, tools/dist/bin/launch.ps1, tools/launcher.ps1)_

## Latest heads

| Repo | Head |
|---|---|
| skuza-oss/vodka | `da4549a766` |
| VGLALALA/vodka-rdna | `88afe4a5f8` |
| larp-more-better/larp-more-better | `2f3d9c9ab3` |
| JaxeMaster/Jaxe | `3642c22d75` |
| VictoryX-dev/Revive | `6372f99a46` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `99732c053d` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `67f740c639` |
| apxllxz/Aetos | `afc0881be6` |

