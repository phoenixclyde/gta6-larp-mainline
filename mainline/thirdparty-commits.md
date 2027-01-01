# Third-party commits — new code commits to triage (auto-generated)

Generated: **2027-01-01T08:22:10Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 103 new code commit(s) (compare-paged)

- `c7c415ac69` 2026-12-31 11:12 [hle] Native & Classic: RC3 QoL fixes, PR #126 RTGI Ultra atlas, RR #114, dated exports, and Benchmark V2  _(files: crates/larp-hle/src/rtultra.rs, crates/larp-modman/src/compat.rs, crates/larp-modman/src/lcp1.rs)_
- `9e7d92bf14` 2026-12-31 07:46 [core] Native & Classic: integrate safe RC3 fixes (RR Auto D, fetch_back, #513-#515, #517, #112/#115/#116/#108/#496)  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/rr.rs, crates/larp-hle/src/settings.rs)_
- `eb484df3a4` 2026-12-31 01:21 [hle] Launcher & Classic: complete all 15 locales, refresh shader pins, and fix tests  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/settings/menu.rs)_
- `11463da81e` 2026-12-31 00:42 [core] Classic & Shaders: disable mesh pack, guard OptiScaler+INT8, fix RenoDX LUT, and merge PRs  _(files: apps/larp/src/native/card.rs, crates/larp-game/src/reno4_rows.rs, crates/larp-gpu/src/overlay/minibar.rs, crates/larp-gpu/src/overlay/tequila_perf.rs …)_
- `eb283cfa90` 2026-12-31 00:42 [shader] Native: fix v1.0.0/RC1 regressions, defaults, lamp shadows, and integrate 12 PRs  _(files: shaders/native-replace/002e93a6cc2aa355.compute.hlsl, shaders/native-replace/07c93bfb77fecebb.compute.hlsl, shaders/native-replace/0e64f14fae060d04.compute.hlsl, shaders/native-replace/96ccb14ef981fd85.compute.hlsl …)_
- `2e82406ddf` 2026-12-30 23:13 [core] Merge pull request #93 from Ememas07/merge/v1.0.1-rc1  _(files: apps/larp/src/buffer_deadline.rs, apps/larp/src/first_person_fov.rs, apps/larp/src/hooks.rs, apps/larp/src/long_noise.rs …)_
- `50c9e21726` 2026-12-30 22:36 [gpu] Texts and comments say Tequila or the game, not the game's name  _(files: crates/larp-gpu/src/overlay/tequila_ui.rs, crates/larp-gpu/src/rrhit.rs, crates/larp-hle/src/modules/kernel.rs, crates/larp-hle/src/mouselook.rs …)_
- `22089018ea` 2026-12-30 22:09 [other] Pack test: the finer hair's two lines are in the recipe  _(files: crates/larp-pack/src/lib.rs)_
- `92c88782f5` 2026-12-30 22:03 [gpu] Classic and Native: lighter 3D model data on NVIDIA cards  _(files: crates/larp-gpu/src/pipeline/host.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/pipeline/meshtrim.rs, crates/larp-gpu/src/shader_links.rs …)_
- `dd6a1e1767` 2026-12-30 22:03 [gpu] Classic and Native: load likely shaders ahead of their first draw  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/created.rs, crates/larp-gpu/src/pipeline/kin.rs, crates/larp-gpu/src/pipeline/make.rs)_
- `607b68eb1a` 2026-12-30 22:03 [other] Classic and Native: street lamps light the road from afar  _(files: apps/larp/src/main.rs, apps/larp/src/run.rs, apps/larp/src/street_lamps.rs)_
- `89a0481f73` 2026-12-30 22:03 [other] Classic and Native: waves in shallow water at the right speed above 30 fps  _(files: apps/larp/src/main.rs, apps/larp/src/run.rs, apps/larp/src/water_step.rs)_
- `8a68509899` 2026-12-30 22:03 [other] Classic and Native: fewer dots in leaves, hair and shadows  _(files: apps/larp/src/hooks.rs, apps/larp/src/long_noise.rs, apps/larp/src/main.rs)_
- `ac8896975b` 2026-12-30 22:03 [other] Classic: saves get their full wait above 30 fps, like in Native  _(files: apps/larp/src/buffer_deadline.rs, apps/larp/src/main.rs, apps/larp/src/patch_pair.rs, apps/larp/src/real.rs …)_
- `9189feea09` 2026-12-30 21:49 [hle] Merge release/v1.0.1-rc1 with Ememas07#86 (hotkeys) into the RC1 candidate  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/mnk.rs, crates/larp-hle/src/settings/menu.rs)_
- `4d7154bb3f` 2026-12-30 21:48 [hle] Merge pull request #86 from kole07139  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/mnk.rs, crates/larp-hle/src/settings/menu.rs)_
- `e3acd5c97c` 2026-12-30 21:07 [core] Input: the right stick icon a movie places itself follows the radio's keys  _(files: crates/larp-formats/src/gfx.rs, crates/larp-game/src/prompts.rs)_
- `0551f4269c` 2026-12-30 20:05 [other] Native: finer hair is on with DLSS and DLAA, and the launcher can turn it off  _(files: crates/larp-pack/src/strands.rs)_
- `578b224b39` 2026-12-30 19:46 [hle] Hotkeys: the keys of Tequila's own features can be changed or turned off  _(files: crates/larp-hle/src/modules/gameinput.rs, crates/larp-hle/src/modules/gameinput/mnk.rs, crates/larp-hle/src/settings/menu.rs)_
- `f7b9ea7597` 2026-12-30 19:11 [other] Native: stop preparing shaders when the driver refuses them all  _(files: apps/larp/src/native/prepare.rs)_
- `01eb395030` 2026-12-30 17:51 [shader] Lamp shadow waves and first bits of nothing: tests, changelog and credits  _(files: crates/larp-shader/src/emit/lower.rs, crates/larp-shader/src/emit/lower/translation_tests.rs)_
- `fb02cd7bc7` 2026-12-30 17:42 [shader] Shaders: no 4,294,967,295 rounds in the visibility heap's clean-up for a count of 0  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/lower.rs, crates/larp-shader/src/emit/mod.rs)_
- `be52c67138` 2026-12-30 17:42 [shader] Native: ray-traced lamp shadows no longer hang Radeon cards  _(files: shaders/native-replace/07c93bfb77fecebb.compute.hlsl)_
- `d31526c8ec` 2026-12-30 17:21 [other] Rain: comes later and goes earlier between dry and wet weather (Classic and Native)  _(files: apps/larp/src/rain.rs)_
- `57185419d4` 2026-12-30 17:04 [gpu] tequila-pc: hide Tequila overlay in Photo Mode and exclude it from saved photos  _(files: crates/larp-gpu/src/overlay.rs, crates/larp-hle/src/mouselook.rs)_
- `f88df93ce4` 2026-12-30 17:04 [hle] tequila-input: detect active Photo Mode via verified static flag  _(files: crates/larp-hle/src/mouselook.rs)_
- `6623492926` 2026-12-30 17:04 [other] Native: remember upload heaps that went astray per Windows build, driver and card  _(files: apps/larp/src/native/card.rs)_
- `1f434d4ebb` 2026-12-30 16:59 [shader] Shaders: a switch that takes chromatic aberration out of the blurs under menus and the lens of scopes  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/mod.rs)_
- `64ab36f814` 2026-12-30 16:59 [gpu] F9: the minimal line gives the VRAM limit with a decimal too  _(files: crates/larp-gpu/src/overlay/minibar.rs)_
- `c10c493d95` 2026-12-30 14:35 [gpu] Classic and Native: leaf shadows as on the PS5 Pro behind LARP_PRO_LEAF_SHADOWS=1 (off by default)  _(files: crates/larp-gpu/src/leaf_shadows.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/shader_replace.rs, shaders/leaf-shadows/README.md …)_
- `710996857a` 2026-12-30 13:55 [hle] Classic: leave the triggers to Impulse VI when it is loaded  _(files: crates/larp-hle/src/modules/gameinput/impulse.rs)_
- `be1cc9422e` 2026-12-30 13:55 [gpu] Classic: Xbox trigger vibration, like in Native  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-hle/Cargo.toml, crates/larp-hle/src/lib.rs …)_
- `c7e166938e` 2026-12-30 13:55 [hle] Classic: DualSense haptics as strong as in Native, without Bluetooth clipping  _(files: crates/larp-hle/src/modules/gameinput/haptics.rs)_
- `f0e1bc3a1f` 2026-12-30 12:43 [shader] Native: leave out the detail material's work of weight zero  _(files: shaders/native/b0e293b1b8fa5a77.pixel.hlsl)_
- `d5e6f7707f` 2026-12-30 12:43 [shader] Native: leave out G-buffer work that is multiplied by zero in three pack programs  _(files: shaders/native/3ec62ecabb36f1d2.pixel.hlsl, shaders/native/BUILD.md, shaders/native/build_all.py, shaders/native/ee41ebc3eb3fbbdc.pixel.hlsl …)_
- `ac51819399` 2026-12-30 12:39 [shader] Native: leave rigid things beside the picture out of the depth passes  _(files: shaders/native/05393503e72397a3.mesh.hlsl, shaders/native/0f50af1be3633c5d.mesh.hlsl, shaders/native/14b229d6926f3e6b.mesh.hlsl, shaders/native/15ac5676f1960a40.mesh.hlsl …)_
- `2123a5021e` 2026-12-30 12:39 [shader] perf(native): leave out unseen work in two water and two car glass shaders  _(files: shaders/native/87e1b24c2ba5f304.pixel.hlsl, shaders/native/BUILD.md, shaders/native/b37565055f2f7d3b.pixel.hlsl, shaders/native/build_all.py …)_
- `fa45b3847d` 2026-12-30 12:38 [shader] Native: share the search for the next occupied fog slice across a wave  _(files: shaders/native/34d88edf583f3778.compute.hlsl, shaders/native/BUILD.md)_
- `a0f6c7bda9` 2026-12-30 12:38 [shader] native/shaders: skip dry pixels and zero-weight wind and detail work  _(files: shaders/native/0e672d60a143115e.pixel.hlsl, shaders/native/573d1857e903fab5.pixel.hlsl, shaders/native/84fa3f0e36ec63f4.pixel.hlsl)_
- `37d754f591` 2026-12-30 12:38 [shader] Native: write out the march of the volumetric spot lights  _(files: shaders/native/15c34c906ac8b908.pixel.hlsl)_
- `0de4ef189c` 2026-12-30 12:38 [shader] Native: read the fuzz lighting's stored light with the surface  _(files: shaders/native/612df2975f0911b8.pixel.hlsl)_
- `44dfe787f9` 2026-12-30 12:38 [shader] Native: walk fewer boxes for prop foliage  _(files: shaders/native/6539386abadf88c7.pixel.hlsl, shaders/native/BUILD.md)_
- `591555c11a` 2026-12-30 12:38 [shader] Native: overlap view and surface reads in four distant shadow traces  _(files: shaders/native/17829ac71aab4e8d.compute.hlsl, shaders/native/BUILD.md, shaders/native/a1b20bc47e3c9597.compute.hlsl, shaders/native/afeea48bbb9913ad.compute.hlsl …)_
- `c2c7fc6602` 2026-12-30 12:37 [shader] Native: share motion, depth-of-field and local exposure work by tile  _(files: shaders/native/291822a279c07067.compute.hlsl, shaders/native/51e19585b4753814.compute.hlsl, shaders/native/BUILD.md, shaders/native/fd46520032208bed.compute.hlsl)_
- `9b730e56f0` 2026-12-30 12:37 [shader] Native: run the shared filter of the screen probes  _(files: shaders/native/BUILD.md)_
- `39028e69b7` 2026-12-30 12:37 [shader] Native: write the sun's shadow in half-lit tiles as one program  _(files: shaders/native/BUILD.md, shaders/native/be6ce5d849d51127.compute.hlsl)_
- `44d64963ee` 2026-12-30 12:37 [shader] Native: work out the wind of props' foliage once for each instance  _(files: shaders/native/55157e536826fe12.mesh.hlsl, shaders/native/89a622617919c92a.mesh.hlsl, shaders/native/910b4be059bfb28f.mesh.hlsl, shaders/native/93b71ecaee341239.mesh.hlsl …)_
- `28d1051476` 2026-12-30 12:37 [shader] native/shaders: 53a2a19cf91c6088 reads first and matches form 0  _(files: shaders/native/53a2a19cf91c6088.mesh.hlsl)_
- `a113f84869` 2026-12-30 12:37 [shader] Native: 2ee026ab4e20bbd5 finds its meshlet where a draw has no list  _(files: shaders/native/2ee026ab4e20bbd5.mesh.hlsl)_
- `ff57bbfeb1` 2026-12-30 12:37 [shader] native/shaders: the mask history pass reads its neighbours' flags once a group  _(files: shaders/native/e535cfd7baac93b8.compute.hlsl)_
- `7befad931b` 2026-12-30 12:37 [shader] Native: reduce depth bins by half-wave and batch history mask reads  _(files: shaders/native/488b12f581b37bfc.compute.hlsl, shaders/native/bad01f53f53248e5.compute.hlsl)_
- `c449d6dc32` 2026-12-30 12:37 [shader] Native: overlap fog depth tests, strand masks and the heat haze output lookup  _(files: shaders/native/3e28ebd6128bd351.compute.hlsl, shaders/native/577248728544d74b.compute.hlsl, shaders/native/731a39171b568298.compute.hlsl)_
- `37ac47202f` 2026-12-30 12:37 [shader] native/shaders: the water's reflection resolve in a third less card time  _(files: shaders/native/9a33a94e28209a2f.compute.hlsl, shaders/native/BUILD.md)_
- `1b1eb45046` 2026-12-30 12:37 [shader] native/shaders: start independent reads together in meshlet culling and the translucent gather  _(files: shaders/native/3b471c122be79b3e.compute.hlsl, shaders/native/940c2635dc1312f4.compute.hlsl)_
- `713d39620d` 2026-12-30 12:37 [shader] Native: reduce shared bank conflicts in the opaque reflection resolve  _(files: shaders/native/71883e40620a567a.compute.hlsl)_
- `37eeef859c` 2026-12-30 12:37 [shader] Native: make the layered wall G-buffer pixel program shorter and faster  _(files: shaders/native/4b3d2c8f7a15e7a1.pixel.hlsl)_
- `930fa14bce` 2026-12-30 12:37 [shader] Native: work out the wind of a tree once for its group in the shadow mesh  _(files: shaders/native/321d411b20a35ef9.mesh.hlsl)_
- `c619a3d496` 2026-12-30 12:37 [shader] Native: simplify vehicle paint blending and six-target packing  _(files: shaders/native/19acd330dacc8f32.pixel.hlsl)_
- `26ef9cde9f` 2026-12-30 12:37 [shader] Native: skip empty light clusters and redundant material samples  _(files: shaders/native/1702071f810bed34.pixel.hlsl, shaders/native/8b901a7fb38c169b.pixel.hlsl)_
- `e79206d0fb` 2026-12-30 12:37 [shader] Native: read earlier what the light of the frames before needs  _(files: shaders/native/34fb51b8a0312e82.compute.hlsl, shaders/native/BUILD.md)_
- `22a0373a18` 2026-12-30 12:37 [shader] Native: read less for people's clothes and skin, and for the light under it  _(files: shaders/native/06d8cea6aafd5613.pixel.hlsl, shaders/native/1b76b94a7050f184.pixel.hlsl, shaders/native/3847458f4cebb0ba.pixel.hlsl, shaders/native/5ab3a670d8e65f7f.pixel.hlsl …)_
- `e292105c39` 2026-12-30 12:37 [shader] Native: vehicle paint asks once what a surface is, and skips what is nought  _(files: shaders/native/0d28ae160c9e5a6b.pixel.hlsl, shaders/native/166fb96b4a4584e0.pixel.hlsl, shaders/native/345dcf8882797846.pixel.hlsl, shaders/native/3bdb791705ef14e0.pixel.hlsl …)_
- `0ffc773715` 2026-12-30 12:37 [shader] native/shaders: the light and fog volume grids look at each light once  _(files: shaders/native/11eeb27c2d15980d.compute.hlsl, shaders/native/55d2bce91ec9abcc.compute.hlsl, shaders/native/7ddd1b511732d145.compute.hlsl, shaders/native/BUILD.md …)_
- `1ad86a9808` 2026-12-30 12:37 [shader] Native: nine rigid mesh programs do four vertices a thread, reads first  _(files: shaders/native/3a087a87f2a2ad3c.mesh.hlsl, shaders/native/3c067b199b10fea2.mesh.hlsl, shaders/native/41746154e1045330.mesh.hlsl, shaders/native/8321022826281144.mesh.hlsl …)_
- `cb8b8460c3` 2026-12-30 12:32 [shader] native/shaders: list the shadow programs v1.0.0 added, so the check passes  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `c78685b397` 2026-12-30 12:29 [shader] native/shaders: hair solver and pedestrian skinning read together  _(files: shaders/native/3a79195f06d3ed85.compute.hlsl, shaders/native/3cf39f4495b908d0.compute.hlsl, shaders/native/889d32cc4e668148.compute.hlsl, shaders/native/BUILD.md …)_
- `ac303652aa` 2026-12-30 12:29 [shader] native/shaders: four shadow passes read their inputs once and together  _(files: shaders/native/0ea6fac38d096770.compute.hlsl, shaders/native/10efcf59eb60cca7.compute.hlsl, shaders/native/764ca63daec9c616.compute.hlsl, shaders/native/87bf9e3f2bf2f052.compute.hlsl …)_
- `f4091162c2` 2026-12-30 12:29 [shader] Native: read less in heat haze and two weathering passes  _(files: shaders/native/0ae87df57872cddb.pixel.hlsl, shaders/native/144249440a4b420e.pixel.hlsl, shaders/native/BUILD.md, shaders/native/b3fab6a7f39d1a6a.pixel.hlsl …)_
- `93377f244c` 2026-12-30 12:05 [gpu] Shader preparation: tell no time left above 30 minutes (Classic and Native)  _(files: apps/larp/src/native/window.rs, crates/larp-gpu/src/overlay/tequila_perf.rs)_
- `18b95bd006` 2026-12-30 10:02 [core] Third-person FOV slider (Classic and Native)  _(files: apps/larp/src/first_person_fov.rs, crates/larp-game/src/settings.rs, crates/larp-hle/src/settings.rs, crates/larp-hle/src/settings/menu.rs …)_
- `6b0d1a65e2` 2026-12-30 09:30 [gpu] Native: count free mouse input during idle saver (#71)  _(files: crates/larp-gpu/src/overlay/advisor.rs, crates/larp-gpu/src/overlay/perf.rs, crates/larp-gpu/src/overlay/tequila_perf.rs, crates/larp-gpu/src/overlay/tequila_ui.rs)_
- `055db71965` 2026-12-30 09:06 [hle] fix(exit_game): hide rows only for loaded NativeQuit  _(files: crates/larp-hle/src/exit_game.rs)_
- `a392543285` 2026-12-30 08:44 [hle] feat(exit_game): auto-skip built-in Exit Game rows when NativeQuit.asi is installed  _(files: crates/larp-hle/src/exit_game.rs)_
- `7b2d489426` 2026-12-30 08:22 [other] feat(mods): LCP1 virtual overlays, script sound folders, patcher warning  _(files: crates/larp-modman/src/lcp1.rs, crates/larp-modman/src/lib.rs)_
- `ea46d997f3` 2026-12-30 08:11 [shader] Native: list the programs that changed since 207a096c again  _(files: shaders/native/BUILD.md)_
- `8cde23a1da` 2026-12-30 08:11 [shader] Native: read four steps of the probe screen trace together  _(files: shaders/native/cb6adcc6da2613ff.compute.hlsl)_
- `cbdeeb651f` 2026-12-30 08:11 [shader] Native: search hair index records cooperatively across each wave  _(files: shaders/native/48426bae580a080c.compute.hlsl, shaders/native/BUILD.md)_
- `6abd2c946a` 2026-12-30 08:11 [shader] Native: run the shared fog march for tiles of classes 4, 7, 18 and 22  _(files: shaders/native-replace/gather_classified.hlsli, shaders/native/481d8caa494c661c.compute.hlsl, shaders/native/776d835da5ffa646.compute.hlsl, shaders/native/7c1419b5888b6d38.compute.hlsl …)_
- `32e9d1a913` 2026-12-30 08:11 [shader] Native: leave out pixel work that is multiplied by zero in four programs  _(files: shaders/native/3711fdad456538a1.pixel.hlsl, shaders/native/6578e6455aa7bedc.pixel.hlsl, shaders/native/6e3dd0a722db7fbd.pixel.hlsl, shaders/native/7bdefdfde461f6e3.pixel.hlsl)_
- `817ef157fa` 2026-12-30 08:11 [shader] Native: start independent reads together in three compute programs  _(files: shaders/native/0c028454b58543f0.compute.hlsl, shaders/native/117143a278e9a631.compute.hlsl, shaders/native/2f03a2df10503cef.compute.hlsl)_
- `c463139917` 2026-12-30 08:11 [shader] Native: start cascade rows and contact steps of the sun shadow together  _(files: shaders/native/191ecaed66eea3b1.compute.hlsl)_
- `f09d060b54` 2026-12-30 08:11 [shader] Native: start the reads of a light record together  _(files: shaders/native/5cf00dc39042edaf.compute.hlsl)_
- `dfc9af90f0` 2026-12-30 08:11 [shader] Native: gather probe rays from aligned records  _(files: shaders/native/6bb493a39685ddcc.compute.hlsl)_
- `dec91ecc0d` 2026-12-30 08:11 [shader] Native: overlap sky and tint reads in the class-zero fog march  _(files: shaders/native/c7feccae4e01e454.compute.hlsl, shaders/native/test_c7feccae4e01e454.py)_
- `081f03ad48` 2026-12-30 08:11 [shader] Native: start the antialiasing resolve's known reads together  _(files: shaders/native/df11dcd012cd7382.compute.hlsl)_
- `20b02f4607` 2026-12-30 08:11 [shader] native/shaders: e5e9af2b makes two fetches only where they count  _(files: shaders/native/e5e9af2bbd2c006a.pixel.hlsl)_
- `77484ebab3` 2026-12-30 08:11 [shader] Native: leave out pixel work that cannot reach the picture in three programs  _(files: shaders/native/983a4ff5b7f5e8b6.pixel.hlsl, shaders/native/c9443dc523f51e29.pixel.hlsl, shaders/native/c94c4c7b5775cc2b.pixel.hlsl)_
- `5690cba885` 2026-12-30 08:11 [shader] Native: six mesh programs start their reads together  _(files: shaders/native/0d9d1c59733d6340.mesh.hlsl, shaders/native/3e6992c064c72c10.mesh.hlsl, shaders/native/792314eae4f7da77.mesh.hlsl, shaders/native/c962201cddbdd7dd.mesh.hlsl …)_
- `aa8047b163` 2026-12-30 08:11 [shader] native/shaders: start independent reads together in three mesh programs  _(files: shaders/native/18bbb989c875c8fb.mesh.hlsl, shaders/native/5cde73a584c9955a.mesh.hlsl, shaders/native/b7a81f5b96f4ca93.mesh.hlsl)_
- `944658e6a1` 2026-12-30 08:11 [shader] native/shaders: read the material masks' specular texel only where it is used  _(files: shaders/native/f0c91b4d2578f5bf.compute.hlsl)_
- `d01013de0b` 2026-12-30 08:11 [shader] native/shaders: describe the probe walk's entries once per tile  _(files: shaders/native/8cb27ccf2d50c606.compute.hlsl)_
- `98e824913f` 2026-12-30 08:11 [shader] native/shaders: bloom downsample and temporal resolve in less card time  _(files: shaders/native/84cab312955c0693.compute.hlsl, shaders/native/93cbd0fbe56c13e3.compute.hlsl, shaders/native/b2b1ea29bc3987db.compute.hlsl)_
- `aec6b08a25` 2026-12-30 08:11 [shader] Native: read the coloured sun shadow's taps together  _(files: shaders/native/ab5455fc6abb804f.compute.hlsl)_
- `cd05f8e4f1` 2026-12-30 08:11 [shader] Native: count screen-space rays once per wave and start skinning reads together  _(files: shaders/native/8f9eb68d0c6dd5cf.compute.hlsl, shaders/native/cb6adcc6da2613ff.compute.hlsl)_
- `2bbe9b09fb` 2026-12-30 08:11 [shader] Native: share the screen probes' filter among a wave's lanes (source)  _(files: shaders/native/17e736204a05a105.compute.hlsl)_
- `04ff0b4f6d` 2026-12-30 08:11 [shader] native/shaders: four screen filters share the texels of a group  _(files: shaders/native/3811b0734e389cd6.compute.hlsl, shaders/native/3d002bca51069e01.compute.hlsl, shaders/native/773e5dd5d74eba77.compute.hlsl, shaders/native/BUILD.md …)_
- `258b99625a` 2026-12-30 08:11 [shader] Native: walk palette meshes through the wind once for both frames  _(files: shaders/native/ca2eb17ebc82d5bf.mesh.hlsl)_
- `ba524e3b65` 2026-12-30 08:11 [shader] Native: work out the wind of a plant once for each instance  _(files: shaders/native/903776ba469c8bac.mesh.hlsl)_
- `c6ef56e7a2` 2026-12-30 08:01 [shader] Native: read together what five programs of our own look at one by one  _(files: shaders/native/BUILD.md, shaders/native/build_all.py)_
- `9f203be19e` 2026-12-30 08:01 [shader] Native: read less and earlier in six pixel programs  _(files: shaders/native/9b75e0fbdd13c3aa.pixel.hlsl, shaders/native/9c4c292ae0e257c9.pixel.hlsl, shaders/native/9e67b86ced357358.pixel.hlsl, shaders/native/d3bf7d8dc468a3d7.pixel.hlsl …)_
- `a6c41d2356` 2026-12-30 07:19 [shader] Native: Steady Indirect Light stays a choice, off by default  _(files: apps/larp/src/native/prepare.rs, shaders/native/BUILD.md, shaders/native/build_all.py)_
- `765ede7d8c` 2026-12-30 07:15 [hle] Complete and correct the Brazilian Portuguese translation  _(files: crates/larp-hle/src/modules/achievements/names/pt-BR.tsv)_
- `2c7e8b6c86` 2026-12-30 06:47 [shader] Native: light from walls and floors no longer flickers  _(files: apps/larp/src/native/prepare.rs, shaders/native/BUILD.md, shaders/native/build_all.py)_

## JaxeMaster/Jaxe — 102 new code commit(s) (compare)

- `b42a953727` 2026-12-31 16:05 [other] fix(launcher): keep Native at full size across launches  _(files: tools/test_scene_tools.ps1)_
- `5480c7e19c` 2026-12-31 16:12 [other] fix(input): keep the mouse turn of a slow frame for the camera  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `f1340278d3` 2026-12-31 16:14 [shader] fix(shaders): keep the lighting flag on very smooth surfaces  _(files: crates/jaxe-shader/tests/material_mask.rs, shaders/replace/fast-cs/f0c91b4d2578f5bf.compute.hlsl, shaders/replace/lighting-history/f0c91b4d2578f5bf.compute.hlsl)_
- `51f7bd787a` 2026-12-31 16:18 [other] fix(gpu): bound direct geometry mappings on RDNA 4  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/geometry_tests.rs, crates/jaxe-gpu/src/pieces.rs)_
- `38b6f2dc26` 2026-12-31 16:18 [other] test(bench): run verified VIrage tracks in isolated Jaxe sessions  _(files: tools/test_virage.py, tools/virage.py)_
- `7cc5662ac8` 2026-12-31 16:19 [other] Merge pull request #1022 from SovietBearz0r/fix/geometry-growth-and-virage  _(files: crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/geometry_tests.rs, crates/jaxe-gpu/src/pieces.rs, tools/test_virage.py …)_
- `0cd745c9f1` 2026-12-31 16:22 [other] fix(gpu): log dropped draws by their real reason  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/work.rs)_
- `0ee9464a13` 2026-12-31 16:25 [other] fix(launcher): explain a start that Windows blocked  _(files: tools/test_crash_prompt.ps1)_
- `22ace02b9d` 2026-12-31 16:28 [other] fix(gpu): name screenshots after the frame they show  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/screenshot.rs)_
- `4fffa8f1e7` 2026-12-31 16:31 [other] fix(runtime): save Photo Mode pictures as PNG files  _(files: crates/jaxe-hle/src/modules/display.rs)_
- `2577e5378f` 2026-12-31 16:39 [other] fix(gpu): give a partly loaded 3D texture its real depth  _(files: crates/jaxe-gpu/src/resource.rs, crates/jaxe-gpu/src/texevents.rs)_
- `fe7cd30ba7` 2026-12-31 16:42 [other] fix(launcher): offer the releases page when GitHub refuses the list  _(files: tools/test_launcher_releases.ps1)_
- `40de0c1d2b` 2026-12-31 16:44 [other] fix(gpu): leave GPU-owned constants out of diagnostic text  _(files: crates/jaxe-gpu/src/draw.rs)_
- `209538ea91` 2026-12-31 17:05 [other] fix(launcher): keep F10 picks after Restart the game  _(files: tools/test_f10_restart.ps1, tools/test_launcher_startup.ps1)_
- `05e53450d6` 2026-12-31 17:07 [other] fix(launcher): stop resetting twelve F10 graphics rows at every start  _(files: tools/test_reflections_launcher.ps1)_
- `11eb276819` 2026-12-31 17:10 [other] fix(launcher): clear the AMD-NR frame generation row on an F10 pick  _(files: tools/test_display_choices.ps1)_
- `cf3cc1a14d` 2026-12-31 17:13 [other] fix(launcher): do not report a finished benchmark lap as a crash  _(files: tools/test_crash_prompt.ps1)_
- `3d200242c7` 2026-12-31 17:41 [other] fix(loader): name the Windows error when no page near the image is given  _(files: crates/jaxe-loader/src/tls.rs, tools/test_crash_prompt.ps1)_
- `5ff16f0f1d` 2026-12-31 17:50 [other] fix(gpu): keep playing when a texture read finds no memory  _(files: apps/jaxe/src/mips.rs, crates/jaxe-gpu/src/mips.rs, crates/jaxe-gpu/src/mips/read_buffers.rs, crates/jaxe-hle/src/modules/dstorage.rs)_
- `4c3b6d5a2f` 2026-12-31 18:08 [other] fix(saves): finish the save being written when the card is lost  _(files: crates/jaxe-hle/src/modules/d3d12x.rs, crates/jaxe-hle/src/modules/xgamesave.rs)_
- `bebcc06420` 2026-12-31 18:11 [other] fix(launcher): explain a refused cache folder when Play exits  _(files: tools/test_crash_prompt.ps1)_
- `f72720f440` 2026-12-31 18:20 [other] fix(audio): play the waiting input before a refilled one  _(files: crates/jaxe-hle/src/modules/audio.rs)_
- `d641285a15` 2026-12-31 18:22 [other] fix(storage): read a damaged compressed block from the drive again  _(files: crates/jaxe-hle/src/modules/dstorage.rs)_
- `18087ffa16` 2026-12-31 18:27 [other] fix(launcher): take restart picks when the window returns  _(files: tools/test_f10_restart.ps1, tools/test_launcher_startup.ps1)_
- `c929819110` 2026-12-31 18:27 [other] fix(framewarp): use the title's own field of view  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/framewarp.rs)_
- `0abb28ea09` 2026-12-31 18:27 [other] fix(loader): survive a thread that ends during a stack dump  _(files: crates/jaxe-loader/src/stacks.rs)_
- `c3c7db8a96` 2026-12-31 18:27 [other] fix(saves): keep a save visible while an old version is in use  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `84388602da` 2026-12-31 18:27 [other] fix(storage): wait and retry a read Windows had no memory for  _(files: crates/jaxe-hle/src/modules/dstorage.rs)_
- `f8776148f3` 2026-12-31 18:27 [other] fix(input): keep two mouse wheel notches apart after a late poll  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs)_
- `9d282d0d79` 2026-12-31 18:27 [other] fix(framewarp): hold the picture still in menus  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `3ac8d62cc0` 2026-12-31 18:27 [other] fix(xasync): run a task queued as a serialized port closes  _(files: crates/jaxe-hle/src/modules/xasync.rs)_
- `b8ed71051b` 2026-12-31 18:27 [other] fix(gpu): keep write locks open when a read lock ends  _(files: crates/jaxe-gpu/src/regions.rs, crates/jaxe-gpu/src/wcheap.rs)_
- `7451313196` 2026-12-31 18:27 [shader] fix(shaders): add the missing buffer offsets in six replacements  _(files: shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/07c93bfb77fecebb.compute.hlsl, shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/559d9f0184e15fe3.compute.hlsl …)_
- `c9c4e12dc1` 2026-12-31 18:27 [other] fix(hooks): collect the scripts' objects until none is left at the end  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/script_objects.rs, apps/jaxe/src/run.rs)_
- `3d60d892eb` 2026-12-31 18:28 [other] fix(saves): do not list a copied save folder as a second save  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `ee7eea3ec9` 2026-12-31 18:28 [other] fix(saves): leave folders made by hand among the saves alone  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `93e29cedbc` 2026-12-31 18:28 [other] fix(shader): repair sun tile flags in the second depth program  _(files: crates/jaxe-shader/src/emit/by_hash/sun_tiles.rs)_
- `7faa37e788` 2026-12-31 18:28 [other] fix(hooks): let a helper that comes late leave when its work is gone  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/workers.rs, apps/jaxe/src/run.rs)_
- `49bc86b537` 2026-12-31 18:28 [other] fix(gpu): pause frame generation when memory is full, not end it  _(files: crates/jaxe-gpu/src/dlssfg.rs)_
- `719fd08d19` 2026-12-31 18:42 [other] fix(diagnostics): count submissions and late Presents where they ran  _(files: crates/jaxe-gpu/src/frame_trace.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/frame_schedule.rs, crates/jaxe-gpu/src/host/hitches.rs)_
- `79fc96bad8` 2026-12-31 18:44 [other] fix(runtime): cover all capture methods the title could ask for  _(files: crates/jaxe-hle/src/modules/display.rs)_
- `e9d5874224` 2026-12-31 20:03 [other] feat(scripts): add opt-in gameplay fixes and frame-rate corrections  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, apps/jaxe/src/script_fixes/clock.rs, apps/jaxe/src/script_fixes/data.rs …)_
- `5ba423cae6` 2026-12-31 20:10 [other] feat(scripts): enable shared gameplay corrections in single-player  _(files: apps/jaxe/src/script_fixes/hooks.rs, apps/jaxe/src/script_fixes/tests.rs, tools/test_auto_profile.ps1)_
- `4dabc0c05f` 2026-12-31 20:15 [other] Merge pull request #1070 from JaxeMaster/feat/gameplay-script-fixes  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, apps/jaxe/src/script_fixes/clock.rs, apps/jaxe/src/script_fixes/data.rs …)_
- `e709d6809b` 2026-12-31 20:18 [other] fix(launcher): load the shared VISE menu with Windows RADV  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/mods.rs, tools/test_auto_tune.ps1)_
- `514de3f6cb` 2026-12-31 20:24 [other] Merge pull request #1071 from SovietBearz0r/fix/radv-vise-loader  _(files: apps/jaxe/src/main.rs, apps/jaxe/src/mods.rs, tools/test_auto_tune.ps1)_
- `8d6125b17f` 2026-12-31 21:25 [other] saves: also leave copied versions, empty folders and taken names alone  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `aff095c26d` 2026-12-31 21:25 [other] framewarp: keep the pad's turn and the first zoomed mouse turn in step  _(files: crates/jaxe-gpu/src/framewarp.rs, crates/jaxe-hle/src/mousehook.rs)_
- `176c596254` 2026-12-31 21:25 [other] loader: say where a crash happened before touching the heap  _(files: crates/jaxe-loader/src/crash.rs, crates/jaxe-loader/tests/crash_without_heap.rs)_
- `0877505a0d` 2026-12-31 22:13 [other] fix(launcher): deploy VISE's table merge helper  _(files: tools/test_vise_menu_key.ps1)_
- `92674e0958` 2026-12-31 22:20 [other] fix(settings): leave Ultra global illumination at the next start  _(files: crates/jaxe-hle/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `d694e7a151` 2026-12-31 22:24 [other] Merge pull request #1017 from E1kka/fix/keep-native-scale  _(files: tools/test_scene_tools.ps1)_
- `5519840d37` 2026-12-31 22:24 [other] Merge pull request #1018 from E1kka/fix/slow-frame-mouse-turn  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `92fb0f48fa` 2026-12-31 22:24 [shader] Merge pull request #1019 from E1kka/fix/material-mask-specular  _(files: crates/jaxe-shader/tests/material_mask.rs, shaders/replace/fast-cs/f0c91b4d2578f5bf.compute.hlsl, shaders/replace/lighting-history/f0c91b4d2578f5bf.compute.hlsl)_
- `4c41ae1aa2` 2026-12-31 22:24 [other] Merge pull request #1023 from E1kka/fix/dropped-draw-reasons  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/work.rs)_
- `06edc261c7` 2026-12-31 22:24 [other] Merge pull request #1024 from E1kka/fix/explain-blocked-start  _(files: tools/test_crash_prompt.ps1)_
- `0f16378a6a` 2026-12-31 22:24 [other] Merge pull request #1025 from E1kka/fix/screenshot-frame  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/diagnostic_tests.rs, crates/jaxe-gpu/src/screenshot.rs)_
- `51a7ec8e50` 2026-12-31 22:24 [other] Merge pull request #1026 from E1kka/fix/photo-mode-save  _(files: crates/jaxe-hle/src/modules/display.rs)_
- `3dfbbcf309` 2026-12-31 22:24 [other] Merge pull request #1027 from E1kka/fix/volume-depth  _(files: crates/jaxe-gpu/src/resource.rs, crates/jaxe-gpu/src/texevents.rs)_
- `ef1d991d20` 2026-12-31 22:24 [other] Merge pull request #1028 from E1kka/fix/version-list-refused  _(files: tools/test_launcher_releases.ps1)_
- `b541c619d2` 2026-12-31 22:24 [other] Merge pull request #1029 from E1kka/fix/diag-constant-preview  _(files: crates/jaxe-gpu/src/draw.rs)_
- `bf35d9f4c5` 2026-12-31 22:24 [other] Merge pull request #1030 from E1kka/fix/f10-restart-picks  _(files: tools/test_f10_restart.ps1, tools/test_launcher_startup.ps1)_
- `0108d60c7a` 2026-12-31 22:24 [other] Merge pull request #1031 from E1kka/fix/f10-own-rows  _(files: tools/test_reflections_launcher.ps1)_
- `3bc23deabb` 2026-12-31 22:24 [other] Merge pull request #1032 from E1kka/fix/f10-frame-gen-off  _(files: tools/test_display_choices.ps1)_
- `3c78d7c2ae` 2026-12-31 22:24 [other] Merge pull request #1033 from E1kka/fix/bench-exit-report  _(files: tools/test_crash_prompt.ps1)_
- `a012ac0bfe` 2026-12-31 22:24 [other] Merge pull request #1035 from E1kka/fix/near-page-error  _(files: crates/jaxe-loader/src/tls.rs, tools/test_crash_prompt.ps1)_
- `adc585a15e` 2026-12-31 22:24 [other] Merge pull request #1036 from E1kka/fix/refused-texture-read  _(files: apps/jaxe/src/mips.rs, crates/jaxe-gpu/src/mips.rs, crates/jaxe-gpu/src/mips/read_buffers.rs, crates/jaxe-hle/src/modules/dstorage.rs)_
- `4570e9ccb2` 2026-12-31 22:24 [other] Merge pull request #1037 from E1kka/fix/audio-input-order  _(files: crates/jaxe-hle/src/modules/audio.rs)_
- `04a0d15a62` 2026-12-31 22:24 [other] Merge pull request #1038 from E1kka/fix/save-on-lost-card  _(files: crates/jaxe-hle/src/modules/d3d12x.rs, crates/jaxe-hle/src/modules/xgamesave.rs)_
- `91c69c9804` 2026-12-31 22:24 [other] Merge pull request #1039 from E1kka/fix/explain-cache-denied  _(files: tools/test_crash_prompt.ps1)_
- `c5c55d8e9b` 2026-12-31 22:24 [other] Merge pull request #1040 from E1kka/fix/reread-bad-block  _(files: crates/jaxe-hle/src/modules/dstorage.rs)_
- `c08a250518` 2026-12-31 22:24 [other] Merge pull request #1041 from E1kka/fix/save-hand-made-folder  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `0d017ea02a` 2026-12-31 22:24 [other] Merge pull request #1042 from E1kka/fix/save-held-leftover  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `9bfbad5574` 2026-12-31 22:25 [other] Merge pull request #1043 from E1kka/fix/save-copied-folder  _(files: crates/jaxe-hle/src/modules/xgamesave.rs)_
- `2a5d4cedec` 2026-12-31 22:25 [other] Merge pull request #1044 from E1kka/fix/read-memory-retry  _(files: crates/jaxe-hle/src/modules/dstorage.rs)_
- `df4ea9c094` 2026-12-31 22:25 [other] Merge pull request #1045 from E1kka/fix/wheel-late-poll  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs)_
- `507e336fe7` 2026-12-31 22:25 [other] Merge pull request #1046 from E1kka/fix/serialized-last-task  _(files: crates/jaxe-hle/src/modules/xasync.rs)_
- `3450da30ed` 2026-12-31 22:25 [other] Merge pull request #1048 from E1kka/fix/stack-dump-ended-thread  _(files: crates/jaxe-loader/src/stacks.rs)_
- `899d983b07` 2026-12-31 22:25 [other] Merge pull request #1049 from E1kka/fix/sun-tile-second-program  _(files: crates/jaxe-shader/src/emit/by_hash/sun_tiles.rs)_
- `c27a779672` 2026-12-31 22:25 [other] Merge pull request #1050 from E1kka/fix/read-unlock-write-lock  _(files: crates/jaxe-gpu/src/regions.rs, crates/jaxe-gpu/src/wcheap.rs)_
- `18f8ddade9` 2026-12-31 22:25 [other] Merge pull request #1051 from E1kka/fix/late-hitch-times  _(files: crates/jaxe-gpu/src/frame_trace.rs, crates/jaxe-gpu/src/host.rs, crates/jaxe-gpu/src/host/frame_schedule.rs, crates/jaxe-gpu/src/host/hitches.rs)_
- `8633392ff9` 2026-12-31 22:25 [other] Merge pull request #1052 from E1kka/fix/frame-gen-full-memory  _(files: crates/jaxe-gpu/src/dlssfg.rs)_
- `5ad1ccef10` 2026-12-31 22:25 [other] Merge pull request #1053 from E1kka/fix/warp-real-fov  _(files: crates/jaxe-gpu/src/dlssfg.rs, crates/jaxe-gpu/src/framewarp.rs, crates/jaxe-hle/src/mousehook.rs)_
- `ecf0fc615e` 2026-12-31 22:25 [other] Merge pull request #1054 from E1kka/fix/warp-still-in-menus  _(files: crates/jaxe-hle/src/modules/gameinput.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `4779eea640` 2026-12-31 22:25 [shader] Merge pull request #1055 from E1kka/fix/raw-read-shifts  _(files: shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/07c93bfb77fecebb.compute.hlsl, shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/559d9f0184e15fe3.compute.hlsl …)_
- `4697915b2e` 2026-12-31 22:25 [other] Merge pull request #1057 from E1kka/fix/script-objects-at-end  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/script_objects.rs, apps/jaxe/src/run.rs)_
- `33dbc74994` 2026-12-31 22:25 [other] Merge pull request #1058 from E1kka/fix/late-helper-null  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/workers.rs, apps/jaxe/src/run.rs)_
- `9ab840244b` 2026-12-31 22:25 [other] Merge pull request #1072 from E1kka/fix/crash-first-line  _(files: crates/jaxe-loader/src/crash.rs, crates/jaxe-loader/tests/crash_without_heap.rs)_
- `a184343970` 2026-12-31 22:25 [other] Merge pull request #1074 from E1kka/fix/gi-down-from-ultra  _(files: crates/jaxe-hle/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `62dcecfe94` 2026-12-31 22:25 [other] Merge pull request #1075 from E1kka/fix/vise-companion-file  _(files: tools/test_vise_menu_key.ps1)_
- `f3111d141b` 2026-12-31 22:31 [other] test(launcher): load Sync-FromRestart where Sync-FromGameNow is tested  _(files: tools/test_auto_profile.ps1, tools/test_auto_tune.ps1, tools/test_flare_launcher.ps1, tools/test_native_fsr.ps1 …)_
- `4a1d7445d9` 2026-12-31 22:31 [other] Merge pull request #1030 from E1kka/fix/f10-restart-picks  _(files: tools/test_auto_profile.ps1, tools/test_auto_tune.ps1, tools/test_flare_launcher.ps1, tools/test_native_fsr.ps1 …)_
- `fb5fc3c4a7` 2026-12-31 22:38 [other] fix(loader): keep the stall report out of hook patches  _(files: crates/jaxe-loader/src/stacks.rs)_
- `4d014901c4` 2026-12-31 22:40 [other] Merge branch 'fix/stall-report-hook-lock'  _(files: crates/jaxe-loader/src/stacks.rs)_
- `ad7a1b52cb` 2026-12-31 23:02 [other] fix(gpu): leave GPU upload heaps off with RADV on Windows  _(files: crates/jaxe-gpu/src/host.rs)_
- `da2336061e` 2026-12-31 23:02 [other] Merge branch 'fix/radv-windows-upload-heaps'  _(files: crates/jaxe-gpu/src/host.rs)_
- `2e3feb74fd` 2026-12-31 23:28 [shader] Merge pull request #1079 from JaxeMaster/release/v2027.01.01.1  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/hooks/script_objects.rs, apps/jaxe/src/hooks/workers.rs, apps/jaxe/src/mips.rs …)_
- `4181ab1a4a` 2026-12-31 23:45 [other] feat(gpu): add native ANR upscaling, ray reconstruction and frame generation  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/anr.rs, crates/jaxe-gpu/src/anr/abi.rs …)_
- `8f11b37ba5` 2027-01-01 01:07 [other] fix(gpu): adapt native ANR output and match scene guides by depth  _(files: crates/jaxe-gpu/src/anr.rs, crates/jaxe-gpu/src/anr/abi.rs, crates/jaxe-gpu/src/anr/guides.hlsl, crates/jaxe-gpu/src/anr/guides.rs …)_
- `9091969e35` 2027-01-01 01:34 [other] fix(overlay): show the requested ANR mode until the first upscale  _(files: crates/jaxe-gpu/src/anr.rs, crates/jaxe-gpu/src/fsr.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/sharpen.rs)_
- `35411e1aff` 2027-01-01 01:46 [other] fix(launcher): default native ANR SR and RR to 20% profile sharpening  _(files: tools/test_auto_tune.ps1, tools/test_sharpen_launcher.ps1)_
- `bb62401b13` 2027-01-01 01:47 [other] Merge pull request #1080 from SovietBearz0r/feat/native-anr  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/Cargo.toml, crates/jaxe-gpu/src/anr.rs, crates/jaxe-gpu/src/anr/abi.rs …)_

## WERFESR/PANDIK-WERFESR-SHADDER — 1 new code commit(s) (compare)

- `6c68f8644b` 2027-01-01 02:11 [gpu] v3.4: a page Mods with our own hero, textures kept by the card's memory, fewer stalls, soft arrival  _(files: apps/larp/src/run.rs, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/mips/pace.rs, crates/larp-gpu/src/pipeline/manifest.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| recompdev/tequila | `156812b6f3` |
| larp-more-better/larp-more-better | `8e9044a022` |
| JaxeMaster/Jaxe | `0523286f85` |
| VictoryX-dev/Revive | `b3ee9f0377` |
| gabztoo/LumeGX-RDNA1 | `36f05f5cc0` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `6c68f8644b` |
| apxllxz/Aetos | `61f0ea8e20` |

