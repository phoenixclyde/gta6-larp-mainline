# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-31T07:58:01Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## JaxeMaster/Jaxe — 28 new code commit(s) (compare)

- `7adb98b2e5` 2026-12-30 17:25 [other] fix(gpu): trace color flashes and reject unrelated buffer writes  _(files: crates/jaxe-gpu/src/flash.rs, crates/jaxe-gpu/src/flash/color.rs, crates/jaxe-gpu/src/lighting_probe.rs, crates/jaxe-gpu/src/lighting_probe/chain.rs …)_
- `0c80140f63` 2026-12-30 17:27 [other] Merge pull request #993 from JaxeMaster/fix/trace-lighting-color-bursts  _(files: crates/jaxe-gpu/src/flash.rs, crates/jaxe-gpu/src/flash/color.rs, crates/jaxe-gpu/src/lighting_probe.rs, crates/jaxe-gpu/src/lighting_probe/chain.rs …)_
- `019ce88d3c` 2026-12-30 18:56 [other] fix(gpu): default fog resolution to 75% on all adapters  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/fog.rs, crates/jaxe-gpu/src/fog/tests.rs, crates/jaxe-gpu/src/host.rs …)_
- `cfc8a5de1c` 2026-12-30 18:57 [other] Merge pull request #994 from SovietBearz0r/fix/default-fog-to-75  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/fog.rs, crates/jaxe-gpu/src/fog/tests.rs, crates/jaxe-gpu/src/host.rs …)_
- `379682ac58` 2026-12-30 20:38 [other] feat(gpu): protect concrete normals from extra upscaler sharpening  _(files: crates/jaxe-gpu/src/descriptor.rs, crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/pipeline.rs …)_
- `e863042fd2` 2026-12-30 20:47 [other] feat(gpu): sharpen textures and protect concrete normals by default  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/sampler.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `0693f64c4a` 2026-12-30 20:48 [other] fix(input): preserve mouse movement when native look resumes  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/mousehook.rs)_
- `bb404165fe` 2026-12-30 20:49 [other] Merge pull request #998 from SovietBearz0r/fix/preserve-mouse-on-camera-return  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/mousehook.rs)_
- `f412fbbd9e` 2026-12-30 21:06 [shader] feat(gpu): extend lighting, transfer scheduling and replay trials  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/relay_copy.rs, crates/jaxe-gpu/src/host/screen_light.rs …)_
- `de7e7ed845` 2026-12-30 21:12 [other] fix(gpu): order direct shop mesh draws on affected Radeons  _(files: crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/pipeline/host.rs)_
- `46e3ce21e8` 2026-12-30 21:35 [other] feat(gpu): enable compatible lighting and streaming paths on auto  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/relay_copy.rs, crates/jaxe-gpu/src/lighting.rs, crates/jaxe-gpu/src/list/noted/demand.rs …)_
- `e87008c5a1` 2026-12-30 21:43 [other] Merge pull request #997 from JaxeMaster/feat/protect-concrete-normals  _(files: crates/jaxe-gpu/src/descriptor.rs, crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/pipeline.rs …)_
- `6b96ab05be` 2026-12-30 21:57 [shader] Merge pull request #999 from SovietBearz0r/feat/renderer-transfer  _(files: apps/jaxe/src/main.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/relay_copy.rs, crates/jaxe-gpu/src/host/screen_light.rs …)_
- `f8b4f9713f` 2026-12-30 22:15 [other] fix(gpu): drain geometry uploads while the registry is busy  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/pieces.rs, crates/jaxe-gpu/src/pieces/ready.rs)_
- `680cd34452` 2026-12-30 22:17 [other] feat(runtime): enable renderer trials and batch simulation work  _(files: apps/jaxe/src/main.rs, tools/test_auto_profile.ps1, tools/test_rebar_launcher.ps1)_
- `c5dba917f7` 2026-12-30 22:41 [shader] feat(renderer): add driving trials and one-start GPU recovery  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, crates/jaxe-core/src/config.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `ee85285277` 2026-12-30 22:51 [other] fix(input): keep Auto button icons stable when prompts reappear  _(files: crates/jaxe-game/src/prompts/hook.rs)_
- `2c75eedfe2` 2026-12-30 22:52 [other] feat(renderer): enable driving features and GPU recovery by default  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-core/src/config.rs, tools/test_auto_tune.ps1)_
- `a0c209f25e` 2026-12-30 23:01 [other] feat(overlay): split Jaxe RAM from system use and show commit in F1  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/sensors.rs, crates/jaxe-gpu/src/overlay/threads.rs)_
- `a8eddbc291` 2026-12-30 23:02 [other] Merge pull request #1002 from JaxeMaster/feat/f1-memory  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/sensors.rs, crates/jaxe-gpu/src/overlay/threads.rs)_
- `16e91ef3b9` 2026-12-30 23:32 [shader] fix(lighting): fade off-center starbursts and limit lens glare  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/corona.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/focused_bloom.rs …)_
- `3e2f23feb0` 2026-12-30 23:55 [other] fix(renderer): preserve object distance when raising tree quality  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-hle/src/settings.rs)_
- `865e1f0031` 2026-12-31 00:12 [shader] Merge pull request #1003 from SovietBearz0r/fix/directional-lens-glare  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/corona.rs, crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/focused_bloom.rs …)_
- `2e874045bc` 2026-12-31 00:13 [other] feat(launcher): offer the latest NoExcuse-FG plugin on Radeon  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/test_auto_tune.ps1, tools/test_native_mochi_ui.ps1, tools/test_noexcuse_fg.ps1)_
- `55196ed54d` 2026-12-31 00:15 [shader] Merge pull request #1001 from SovietBearz0r/feat/driving-and-rendering  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, crates/jaxe-core/src/config.rs, crates/jaxe-gpu/src/barriers.rs …)_
- `96f0be4276` 2026-12-31 00:15 [other] feat(launcher): bundle Windows RADV and select its engine automatically  _(files: tools/check_release_zip.py, tools/radv-windows/README.md, tools/radv-windows/package.json, tools/radv-windows/prepare_sources.py …)_
- `77e9822019` 2026-12-31 00:17 [other] Merge pull request #1006 from JaxeMaster/feat/bundle-windows-radv  _(files: tools/check_release_zip.py, tools/radv-windows/README.md, tools/radv-windows/package.json, tools/radv-windows/prepare_sources.py …)_
- `8d4199947e` 2026-12-31 00:23 [other] Merge pull request #1005 from SovietBearz0r/feat/noexcuse-fg  _(files: crates/jaxe-gpu/src/overlay/perf.rs, tools/test_auto_tune.ps1, tools/test_native_mochi_ui.ps1, tools/test_noexcuse_fg.ps1)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `4d901129a0` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `8d4199947e` |
| VictoryX-dev/Revive | `aadd725cf2` |
| gabztoo/LumeGX-RDNA1 | `36f05f5cc0` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `eee554e3dd` |
| apxllxz/Aetos | `61f0ea8e20` |

