# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-25T07:40:40Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## larp-more-better/larp-more-better — 4 new code commit(s) (compare-failed:HTTP 404)

- `eb5ba05611` 2026-12-21 08:27 [gpu] Release larp-more-better v0.8.1 (engine ec5b73a, launcher 258ed19)  _(files: apps/larp/src/main.rs, apps/larp/src/mods.rs, apps/larp/src/nvprofile.rs, apps/larp/src/run.rs …)_
- `8e4435261e` 2026-12-20 22:05 [core] Release larp-more-better v0.8.0 (engine 4f79012, launcher f2d40e6)  _(files: apps/larp/Cargo.toml, apps/larp/src/advisor.rs, apps/larp/src/bench_route.rs, apps/larp/src/first_person_fov.rs …)_
- `997dd4ef23` 2026-12-16 22:59 [gpu] Release larp-more-better v0.6.3 (e605cbd)  _(files: crates/larp-gpu/src/perf_flags.rs, crates/larp-shader/src/emit/buffer_tests.rs, crates/larp-shader/src/emit/exchanges.rs, crates/larp-shader/src/emit/lower.rs …)_
- `0d3544b220` 2026-12-16 19:22 [core] Publish v0.6.2 engine (a712fff) and launcher (ea31960) source tree  _(files: apps/larp/Cargo.toml, apps/larp/build.rs, apps/larp/src/advisor.rs, apps/larp/src/agility.rs …)_

## JaxeMaster/Jaxe — 29 new code commit(s) (compare)

- `af6d42a85e` 2026-12-23 20:16 [other] feat(launcher): restore the accent colour run on sidebar tabs  _(files: tools/test_launcher_responsiveness.ps1)_
- `cc17aa653d` 2026-12-23 22:50 [other] feat(input): hold the car rev throttle where W and S leave it  _(files: crates/jaxe-game/src/prompts.rs, crates/jaxe-game/src/prompts/hook.rs, crates/jaxe-hle/src/lib.rs, crates/jaxe-hle/src/modules/gameinput/analog.rs …)_
- `3e2bc6df49` 2026-12-24 00:53 [other] fix(loader): a report that cannot be printed no longer ends the process  _(files: crates/jaxe-core/src/logging.rs, crates/jaxe-loader/src/crash.rs)_
- `e13bd96125` 2026-12-24 09:06 [other] fix(gpu): count staged payload and fully merged sends once  _(files: crates/jaxe-gpu/src/heapfeed.rs)_
- `76f75d1137` 2026-12-24 09:13 [other] perf(gpu): plan staged writes in place and batch independent copy uploads  _(files: crates/jaxe-gpu/src/heapfeed.rs, crates/jaxe-gpu/src/heapfeed/plan.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs)_
- `918bfea062` 2026-12-24 09:13 [other] perf(bench): split slow submission setup into six timed intervals  _(files: crates/jaxe-gpu/src/host.rs)_
- `a253990a21` 2026-12-24 09:22 [other] fix(gpu): count retained uploads before coalescing graphics copies  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs)_
- `964d80af36` 2026-12-24 09:23 [other] perf(gpu): avoid redundant descriptor work when returning view slots  _(files: crates/jaxe-gpu/src/descriptor.rs, crates/jaxe-gpu/src/descriptor/host.rs, crates/jaxe-gpu/src/slotfree.rs, crates/jaxe-gpu/src/texevents.rs)_
- `ae1f9b3c49` 2026-12-24 09:33 [other] perf(rt): prototype packed triangle index loads for position copies  _(files: crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/host/diagnostic_tests/rt_positions.rs, crates/jaxe-gpu/src/rt.rs)_
- `6c9bcff1d8` 2026-12-24 09:34 [other] test(gpu): flush hitch trace logs before child process exit  _(files: crates/jaxe-gpu/src/host/hitches.rs)_
- `6869887a8f` 2026-12-24 09:42 [other] perf(bench): attribute rejected static BLAS inputs and recorded DXR builds  _(files: crates/jaxe-gpu/src/pieces.rs, crates/jaxe-gpu/src/rt.rs, crates/jaxe-gpu/src/rt/static_reuse.rs, crates/jaxe-gpu/src/rtfast.rs …)_
- `2acc69a512` 2026-12-24 09:54 [other] perf(rt): validate packed index footprints for opt-in static BLAS reuse  _(files: crates/jaxe-gpu/src/pieces.rs, crates/jaxe-gpu/src/pieces/packed.rs, crates/jaxe-gpu/src/rt/static_reuse.rs)_
- `6fc899ef90` 2026-12-24 10:22 [other] fix(gpu): ignore unavailable queue load in profiling and Auto VRS  _(files: crates/jaxe-gpu/src/draw/vrs.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/clock_tests.rs, crates/jaxe-gpu/src/perflog.rs)_
- `87bed7ac12` 2026-12-24 10:30 [other] perf(gpu): limit staged submission sharing to benchmark builds  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs)_
- `2bfa1d88a1` 2026-12-24 10:39 [other] perf(launcher): enable packed RT and staged uploads on Radeon RX 7000  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/cardmem/rx7000.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs …)_
- `e811395127` 2026-12-24 10:40 [other] perf(gpu): enable RX 7000 rendering defaults and fix Auto VRS (#653)  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/cardmem/rx7000.rs, crates/jaxe-gpu/src/descriptor.rs, crates/jaxe-gpu/src/descriptor/host.rs …)_
- `ddf8a74e14` 2026-12-24 13:48 [other] fix(shader): reduce RX 6000 carpet flicker by delaying pixel rejection (#657)  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/tests/rx6000_live.rs)_
- `c9ad08c5f8` 2026-12-24 14:35 [other] fix(launcher): send Depth of field Off to the engine (#649)  _(files: tools/test_cpu_benchmark.ps1)_
- `ea616edb5c` 2026-12-24 14:39 [other] perf(gpu): enable rendering optimizations on matching RX 6000 cards (#658)  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/cardmem/radeon.rs, crates/jaxe-gpu/src/cardmem/rx7000.rs, crates/jaxe-gpu/src/host.rs …)_
- `6af9cf7754` 2026-12-24 20:21 [other] feat(launcher): delete community mods and individual mod files  _(files: tools/test_launcher_responsiveness.ps1)_
- `b7191a8eb9` 2026-12-24 20:43 [other] fix(bench): wait for a presented detached view before timing a lap  _(files: crates/jaxe-hle/src/benchfly.rs)_
- `34e079073f` 2026-12-24 20:43 [shader] feat(gpu): add experimental Radeon RX 400/500 Polaris support  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/askwhy.rs, crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/barriers/legacy.rs …)_
- `d2987f2f80` 2026-12-24 20:46 [other] fix(bench): skip missing CPU samples and preserve measured zero  _(files: crates/jaxe-gpu/src/perflog.rs, tools/test_cpu_benchmark.ps1)_
- `ffae77f507` 2026-12-24 21:29 [other] feat(hud): show the GPU profile and qualify CPU and GPU limits (#676)  _(files: crates/jaxe-gpu/src/frame.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/threads.rs, tools/test_auto_profile.ps1)_
- `ad860a58c5` 2026-12-24 21:32 [other] Merge pull request #673 from SovietBearz0r/fix/missing-cpu-samples  _(files: crates/jaxe-gpu/src/perflog.rs, tools/test_cpu_benchmark.ps1)_
- `f38e3080da` 2026-12-24 21:32 [other] Merge pull request #664 from SovietBearz0r/feat/delete-mod  _(files: tools/test_launcher_responsiveness.ps1)_
- `3278e0ee1e` 2026-12-24 21:32 [shader] Merge pull request #672 from SovietBearz0r/feat/polaris-auto  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/askwhy.rs, crates/jaxe-gpu/src/barriers.rs, crates/jaxe-gpu/src/barriers/legacy.rs …)_
- `5d87599f32` 2026-12-24 21:35 [other] Merge pull request #623 from Nahkaisukki/feat/nav-text-colour-run  _(files: tools/test_launcher_responsiveness.ps1)_
- `34f8a9a6e7` 2026-12-24 21:36 [other] Merge pull request #629 from JaxeMaster/fix/crash-report-stderr  _(files: crates/jaxe-core/src/logging.rs, crates/jaxe-loader/src/crash.rs)_

## gabztoo/LumeGX-RDNA1 — 8 new code commit(s) (compare)

- `3d4a42748b` 2026-12-24 16:00 [other] Launcher: Home's upscaling list offers both of HelixSR's networks  _(files: apps/larp-launcher/src/vista.rs)_
- `c7afca5cfd` 2026-12-24 16:04 [other] Merge pull request #294 from gabztoo/ticklect/show-both-dlss-networks  _(files: apps/larp-launcher/src/vista.rs)_
- `34e5249ea3` 2026-12-24 21:03 [core] F10: how much each graphics setting weighs, and the VRAM it takes on this PC  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/lib.rs, crates/larp-gpu/src/hostmem.rs, crates/larp-gpu/src/lib.rs …)_
- `02ad776231` 2026-12-24 21:25 [gpu] Hold the frame-rate cap after a slow frame, and keep frame generation even at low rates  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgpace.rs, crates/larp-gpu/src/fgplace.rs, crates/larp-gpu/src/frame.rs)_
- `f0f4f3a028` 2026-12-24 21:35 [core] Merge pull request #299 from gabztoo/f10-impact-meter  _(files: crates/larp-game/src/impact.rs, crates/larp-game/src/lib.rs, crates/larp-gpu/src/hostmem.rs, crates/larp-gpu/src/lib.rs …)_
- `b638dcbee1` 2026-12-24 21:56 [gpu] Merge pull request #300 from gabztoo/steady-pacing-and-cap  _(files: crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/fgpace.rs, crates/larp-gpu/src/fgplace.rs, crates/larp-gpu/src/frame.rs)_
- `2f4f003e3a` 2026-12-24 22:13 [core] Frame generation in small steps, and to a frame rate  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs …)_
- `b0c41b51df` 2026-12-24 22:25 [core] Merge pull request #302 from gabztoo/mvfg-rate-slider  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 2 new code commit(s) (compare)

- `b4a573fe53` 2026-12-24 20:57 [gpu] Hitches on PCs short of RAM: what waited for the hard disk no longer does  _(files: crates/larp-gpu/Cargo.toml, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/driverhome.rs, crates/larp-gpu/src/fresh.rs …)_
- `814cc66ef3` 2026-12-25 05:47 [gpu] Freezes on PCs short of RAM: the title's files are read past Windows' file cache  _(files: crates/larp-gpu/Cargo.toml, crates/larp-gpu/src/driverhome.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_

## apxllxz/Aetos — 1 new code commit(s) (compare)

- `758bf4f9c5` 2026-12-24 20:06 [core] release: Aetos 1.9.24 — fix audio static/cuts (libopus 1.5.2 + DSP dry bypass), AMD shaders and microstutter fixes  _(files: apps/larp/build.rs, apps/larp/src/hooks.rs, crates/aetos-opus/Cargo.toml, crates/aetos-opus/build.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `1ef00cb203` |
| larp-more-better/larp-more-better | `eb5ba05611` |
| JaxeMaster/Jaxe | `484367d1bd` |
| VictoryX-dev/Revive | `629f4dd08f` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `b0c41b51df` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `77451a5c19` |
| apxllxz/Aetos | `758bf4f9c5` |

