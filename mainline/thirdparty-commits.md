# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-20T16:35:44Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## VGLALALA/vodka-rdna — 2 new code commit(s) (compare)

- `3a3b2f31eb` 2026-12-20 00:20 [gpu] Port upstream VODKA 0.8.1's shader translator GPU passes  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/shader_cache.rs, crates/larp-gpu/src/shader_replace.rs, crates/larp-shader/Cargo.toml …)_
- `8d45887201` 2026-12-20 07:54 [gpu] Merge commit '3a3b2f31' into release/v1.5.0-pre.2  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/shader_cache.rs, crates/larp-gpu/src/shader_replace.rs, crates/larp-shader/Cargo.toml …)_

## JaxeMaster/Jaxe — 59 new code commit(s) (compare)

- `3b6c0c00e7` 2026-12-19 23:32 [other] fix(gpu): keep an optional HUD-free scene for AMD FSR pacing  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/fsrfg.rs, crates/jaxe-gpu/src/fsrfg/hudless.rs)_
- `2763c9c52e` 2026-12-20 06:49 [other] fix(launcher): keep F10 sharpening changes across restarts  _(files: tools/test_sharpen_launcher.ps1)_
- `0f0d8fea52` 2026-12-20 07:43 [other] fix(launcher): keep the latest crash logs in report uploads  _(files: tools/test_report_bundle.ps1)_
- `3ce70ad9c7` 2026-12-20 08:38 [other] fix(launcher): explain PowerShell parameter errors on startup and Play  _(files: tools/test_launcher_startup.ps1)_
- `1f04ec601d` 2026-12-20 09:50 [other] fix(gpu): extend the AMD reticle relay to missing red-dot variants  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/ret_b.rs, crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-gpu/src/pipeline/host/ret_b.rs …)_
- `e8576a0ee5` 2026-12-20 10:00 [other] fix(graphics): use a compatible Series S game upscaler outside 1080p  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-ultrawide/src/lib.rs, crates/jaxe-ultrawide/src/patches.rs)_
- `02555c5089` 2026-12-20 10:11 [other] fix(gpu): stop Play when no compatible D3D12 device is available  _(files: apps/jaxe/src/run.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/lib.rs, tools/test_crash_prompt.ps1)_
- `6eb13fb517` 2026-12-20 10:28 [other] fix(gpu): keep fence values and device errors in relay stall reports  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/stall.rs)_
- `b7ff073250` 2026-12-20 10:51 [other] Merge pull request #371 from JaxeMaster/fix/keep-crash-report-logs  _(files: tools/test_report_bundle.ps1)_
- `b3ff18fcdd` 2026-12-20 10:52 [other] Merge pull request #372 from JaxeMaster/fix/launcher-parameter-diagnostics  _(files: tools/test_launcher_startup.ps1)_
- `55227aa91f` 2026-12-20 10:52 [other] Merge pull request #365 from JaxeMaster/fix/f10-sharpening  _(files: tools/test_sharpen_launcher.ps1)_
- `3b15b38647` 2026-12-20 10:57 [other] Merge pull request #376 from JaxeMaster/fix/enhanced-barriers-startup  _(files: apps/jaxe/src/run.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/lib.rs, tools/test_crash_prompt.ps1)_
- `7f4c3f909f` 2026-12-20 10:57 [other] Merge pull request #375 from JaxeMaster/fix/series-s-game-upscaler  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/run.rs, crates/jaxe-ultrawide/src/lib.rs, crates/jaxe-ultrawide/src/patches.rs)_
- `103e3e4e5a` 2026-12-20 10:57 [other] Merge pull request #377 from JaxeMaster/fix/relay-stall-diagnostics  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/stall.rs)_
- `34ab4778d2` 2026-12-20 11:02 [other] Merge pull request #374 from JaxeMaster/fix/amd-reticle-variants  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/draw/ret_b.rs, crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-gpu/src/pipeline/host/ret_b.rs …)_
- `2166b22713` 2026-12-20 11:08 [other] feat(launcher): let players rename saved setups on the Play tab  _(files: tools/test_setup_names.ps1)_
- `ec7cf2191d` 2026-12-20 11:20 [other] fix(gpu): retain FSR scenes until the presenter detaches  _(files: crates/jaxe-gpu/src/fsrfg.rs, crates/jaxe-gpu/src/host.rs)_
- `2771b79722` 2026-12-20 11:20 [other] fix(input): restore the Windows pointer on menu entry  _(files: crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/modules/lifecycle.rs)_
- `f28094c62e` 2026-12-20 11:33 [other] fix(launcher): keep crash headlines tied to the reported session  _(files: tools/test_crash_prompt.ps1, tools/test_launcher_responsiveness.ps1)_
- `ab86b9817e` 2026-12-20 11:42 [other] fix(memory): reject write-combined allocations when page commits fail  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/hooks.rs, crates/jaxe-gpu/src/wcdemand.rs)_
- `13343772e2` 2026-12-20 11:59 [other] feat(overlay): add a one-row F9 display and smooth the FPS counter  _(files: crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/overlay/font.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-hle/src/modules/gameinput.rs …)_
- `821948a3a9` 2026-12-20 12:08 [other] fix(launcher): keep F10 pad and HUD choices during save migration  _(files: tools/test_launcher_saves.ps1)_
- `021ee69dc9` 2026-12-20 12:19 [other] fix(launcher): show light trigger keys for safe drilling and revs  _(files: tools/test_launcher_turkish.ps1)_
- `00de0c2be4` 2026-12-20 12:29 [other] fix(launcher): group repeated Windows quota dialogs  _(files: tools/test_launcher_startup.ps1)_
- `d7dedde117` 2026-12-20 12:42 [other] fix(launcher): keep early pager refusals in allocation diagnostics  _(files: tools/test_crash_prompt.ps1)_
- `4f962bd352` 2026-12-20 12:51 [other] chore(shaders): snapshot the release sources for cache compatibility  _(files: crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/opt.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/tree.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/shader.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/lib.rs.txt)_
- `5ef57a502f` 2026-12-20 12:51 [other] perf(shaders): add opt-in PLACE for screen probe ray activation  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/src/emit/bitcode/opt.rs, crates/jaxe-shader/src/emit/bitcode/opt/place.rs, crates/jaxe-shader/src/emit/bitcode/tree.rs …)_
- `5deb24a2c6` 2026-12-20 12:56 [other] fix(launcher): show the VISE fallback key and log it on launch  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1, tools/test_vise_menu_key.ps1)_
- `f26ca7ad5e` 2026-12-20 13:17 [other] feat(input): let players hold a key for on-foot controls while driving  _(files: crates/jaxe-hle/src/iconswap.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs …)_
- `fd8baa0227` 2026-12-20 13:31 [other] fix(launcher): refresh ReBAR diagnostics when the GPU profile changes  _(files: tools/test_auto_profile.ps1, tools/test_rebar_launcher.ps1)_
- `218c016cd7` 2026-12-20 13:46 [other] fix(input): keep the gamepad connected across host slot changes  _(files: crates/jaxe-hle/src/modules/gameinput.rs)_
- `e494222f7e` 2026-12-20 14:02 [other] fix(overlay): fit the full F9 panel when VRAM rows grow  _(files: crates/jaxe-gpu/src/overlay.rs)_
- `bded3943ea` 2026-12-20 14:16 [other] fix(input): check Steam actions before reporting the backend ready  _(files: crates/jaxe-hle/src/modules/gameinput/steam_input.rs)_
- `240b3f5729` 2026-12-20 14:33 [other] fix(window): fit the fallback window to the desktop work area  _(files: crates/jaxe-gpu/src/host.rs, tools/test_launcher_turkish.ps1)_
- `2c37a9e443` 2026-12-20 14:51 [other] fix(gpu): respect padded rows when reading phone photos  _(files: apps/jaxe/src/copyback.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-gpu/src/copyback/buffers.rs)_
- `f3bc26caf1` 2026-12-20 15:40 [other] feat(launcher): default the shader optimizer selector to Auto  _(files: crates/jaxe-shader/tests/probe.rs, tools/test_auto_profile.ps1, tools/test_launcher_turkish.ps1, tools/test_rx6000_auto.ps1)_
- `07a25c97df` 2026-12-20 15:55 [other] perf(shaders): select PLACE in Auto for RX 6000 screen probes  _(files: crates/jaxe-gpu/src/cardmem/rx6000.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/src/emit/probe.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `ecdf14e20f` 2026-12-20 15:59 [other] Merge pull request #396 from JaxeMaster/perf/probe-shader-placement  _(files: crates/jaxe-gpu/src/cardmem/rx6000.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/opt.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/tree.rs.txt …)_
- `54d557fc8e` 2026-12-20 16:05 [other] test(launcher): keep both ReBAR and optimizer checks after merge  _(files: crates/jaxe-gpu/src/cardmem/rx6000.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/opt.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/tree.rs.txt …)_
- `3fab1d86e9` 2026-12-20 16:09 [other] Merge pull request #385 from JaxeMaster/feat/rename-saved-setups  _(files: tools/test_setup_names.ps1)_
- `824308fafc` 2026-12-20 16:10 [other] Merge pull request #389 from JaxeMaster/fix/session-crash-headlines  _(files: tools/test_crash_prompt.ps1, tools/test_launcher_responsiveness.ps1)_
- `3b11037885` 2026-12-20 16:11 [other] Merge pull request #393 from JaxeMaster/fix/light-trigger-guide  _(files: tools/test_launcher_turkish.ps1)_
- `07785bba2d` 2026-12-20 16:11 [other] test(launcher): keep window and optimizer checks together  _(files: crates/jaxe-gpu/src/cardmem/rx6000.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/opt.rs.txt, crates/jaxe-shader/key-sources/v2026.12.20.1/emit/bitcode/tree.rs.txt …)_
- `5598990513` 2026-12-20 16:11 [other] Merge pull request #394 from JaxeMaster/fix/quota-dialog-loop  _(files: tools/test_launcher_startup.ps1)_
- `50dd15a9c9` 2026-12-20 16:12 [other] Merge pull request #395 from JaxeMaster/fix/pager-failure-details  _(files: tools/test_crash_prompt.ps1)_
- `d2169976c2` 2026-12-20 16:13 [other] Merge pull request #397 from JaxeMaster/fix/vise-key-display  _(files: tools/test_auto_tune.ps1, tools/test_launcher_responsiveness.ps1, tools/test_vise_menu_key.ps1)_
- `f2c9445dba` 2026-12-20 16:16 [other] Merge pull request #399 from JaxeMaster/fix/refresh-gpu-diagnostics  _(files: tools/test_auto_profile.ps1, tools/test_rebar_launcher.ps1)_
- `2207ed9c0e` 2026-12-20 16:16 [other] Merge pull request #392 from JaxeMaster/fix/preserve-f10-migration  _(files: tools/test_launcher_saves.ps1)_
- `6d583cfb66` 2026-12-20 16:33 [other] Merge pull request #403 from JaxeMaster/fix/fit-presentation-window  _(files: crates/jaxe-gpu/src/host.rs, tools/test_launcher_turkish.ps1)_
- `7f3c55a823` 2026-12-20 16:33 [other] Merge pull request #388 from JaxeMaster/fix/menu-cursor-visibility  _(files: crates/jaxe-hle/src/modules/gameinput/native_mouse.rs, crates/jaxe-hle/src/modules/lifecycle.rs)_
- `f6a68f7827` 2026-12-20 16:33 [other] Merge pull request #390 from JaxeMaster/fix/wc-heap-commit-failure  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/hooks.rs, crates/jaxe-gpu/src/wcdemand.rs)_
- `ddcbdfb9a4` 2026-12-20 16:33 [other] Merge pull request #400 from JaxeMaster/fix/gamepad-handoff  _(files: crates/jaxe-hle/src/modules/gameinput.rs)_
- `93342acb28` 2026-12-20 16:33 [other] Merge pull request #402 from JaxeMaster/fix/verify-steam-actions  _(files: crates/jaxe-hle/src/modules/gameinput/steam_input.rs)_
- `60a44a4198` 2026-12-20 16:33 [other] Merge pull request #401 from JaxeMaster/fix/fit-f9-pool-rows  _(files: crates/jaxe-gpu/src/overlay.rs)_
- `ee2bcfbf10` 2026-12-20 16:33 [other] Merge pull request #391 from JaxeMaster/feat/f9-frame-strip  _(files: crates/jaxe-gpu/src/overlay.rs, crates/jaxe-gpu/src/overlay/font.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-hle/src/modules/gameinput.rs …)_
- `6cae527c84` 2026-12-20 16:33 [other] Merge pull request #404 from JaxeMaster/fix/phone-photo-pitch  _(files: apps/jaxe/src/copyback.rs, crates/jaxe-game/src/hooks.rs, crates/jaxe-gpu/src/copyback/buffers.rs)_
- `a8695cba5b` 2026-12-20 16:34 [other] Merge pull request #363 from JaxeMaster/fix/fsr-proxy-hud  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/fsrfg.rs, crates/jaxe-gpu/src/fsrfg/hudless.rs, crates/jaxe-gpu/src/host.rs)_
- `a0ede827c5` 2026-12-20 16:34 [other] Merge main and keep the Steam Link and on-foot controls instructions  _(files: apps/jaxe/Cargo.toml, apps/jaxe/src/copyback.rs, apps/jaxe/src/hooks.rs, crates/jaxe-game/src/hooks.rs …)_
- `a9d6386295` 2026-12-20 16:34 [other] Merge pull request #398 from JaxeMaster/feat/hold-on-foot-controls  _(files: crates/jaxe-hle/src/iconswap.rs, crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 7 new code commit(s) (compare)

- `6fb6717aaa` 2026-12-20 11:19 [gpu] XeSS frame generation 3x/4x on NVIDIA and AMD (from vodka-rdna a757f2b)  _(files: crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/xefg.rs, crates/larp-gpu/src/xepacing.rs …)_
- `414a238e06` 2026-12-20 11:19 [gpu] First-chance exception reports: first three per address in full, repeats counted  _(files: crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-loader/src/crash.rs)_
- `4d01628a7a` 2026-12-20 11:19 [gpu] Discord presence (opt-in) and the launcher's last five sessions  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/src/werfesr/actions.rs, crates/larp-hle/src/werfesr/mod.rs …)_
- `d35e263899` 2026-12-20 11:19 [gpu] VODKA 0.8 visual fixes (opt-in) and translations kept in memory on a full disk  _(files: crates/larp-gpu/src/shader_cache.rs, crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/cube_arrays.rs, crates/larp-shader/src/emit/by_hash/rounded_point_samples.rs …)_
- `7e143f023d` 2026-12-20 11:19 [hle] Discord presence: log the first status shown and a refused one  _(files: crates/larp-hle/src/werfesr/presence.rs)_
- `8bdf6ac37f` 2026-12-20 11:19 [core] Built-in DLSS 5 (VODKA's neural rendering), opt-in, without MFG Unlocker or ReShade  _(files: apps/larp/src/run.rs, crates/larp-game/src/settings.rs, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/dlss.rs …)_
- `ea8a67e4c9` 2026-12-20 15:38 [gpu] Opt-in: preload the pipelines earlier runs drew whatever the free RAM (LARP_PRELOAD_DRAWN_PHYS_MB)  _(files: crates/larp-gpu/src/pipeline/make.rs, crates/larp-gpu/src/pipeline/manifest.rs)_

## Latest heads

| Repo | Head |
|---|---|
| skuza-oss/vodka | `da4549a766` |
| VGLALALA/vodka-rdna | `bcc6cc1b38` |
| recompdev/tequila | `5ec53af67f` |
| larp-more-better/larp-more-better | `2f3d9c9ab3` |
| JaxeMaster/Jaxe | `a9d6386295` |
| VictoryX-dev/Revive | `6372f99a46` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `99732c053d` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `5632898ff3` |
| apxllxz/Aetos | `afc0881be6` |

