# Third-party commits — new code commits to triage (auto-generated)

Generated: **2026-12-21T11:25:01Z** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand.

Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.

## recompdev/tequila — 163 new code commit(s) (compare-failed:TimeoutError: The read operation timed out)

- `5caa26ff1e` 2026-12-20 17:29 [core] copyback: correct phone photo reader pitch and say which path photos take  _(files: apps/larp/src/copyback.rs, apps/larp/src/hooks.rs, crates/larp-game/src/hooks.rs, crates/larp-gpu/src/copyback/buffers.rs)_
- `5a68a9dcbb` 2026-12-20 17:28 [shader] 0.5.1: keep the v0.5.0 shaders and shader translator  _(files: crates/larp-shader/src/emit/bitcode/lds_preload.rs, crates/larp-shader/src/emit/bitcode/load_vec.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/bitcode/opt/bitcode_passes.rs …)_
- `b7b82887ec` 2026-12-20 17:11 [gpu] gpu: submit ahead off by default again  _(files: crates/larp-gpu/src/submitahead.rs)_
- `040da0b032` 2026-12-20 16:43 [gpu] Merge branch 'friend/v051-phase1' into tequila/v0.5.1-friend  _(files: apps/larp/src/hooks.rs, apps/larp/src/jobpool.rs, apps/larp/src/subrender.rs, apps/larp/src/title_opt.rs …)_
- `29c6767d7f` 2026-12-20 16:08 [gpu] perf(gpu): boost heap-pass workers off EcoQoS with 32-slot chunks and enable LARP_COPY_MEMO by default  _(files: crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/draw.rs)_
- `049a896c1b` 2026-12-20 16:08 [gpu] gpu: trim the driver cache once at the onset of RAM pressure again  _(files: crates/larp-gpu/src/heaps.rs)_
- `c7791bc5c1` 2026-12-20 16:07 [gpu] 0.5.1: raw shadow programs built into tequila.exe so 0.4.3 can update  _(files: apps/larp/build.rs, apps/larp/src/main.rs, crates/larp-gpu/src/shader_replace.rs)_
- `f69774bdac` 2026-12-20 15:35 [gpu] perf(gpu): wire single-lookup mirror_for_heap_pass_watched into parallel heap pass  _(files: crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/draw.rs)_
- `b4b0802135` 2026-12-20 15:32 [shader] Trim 2dc364df reservoir exit and specular control flow  _(files: shaders/replace/2dc364df5d3278b8.compute.hlsl)_
- `f436034a9d` 2026-12-20 15:32 [shader] Merge w2-a20: v051-w2-a20-hlsl-57724872-f0c91b4d-vgpr-opt  _(files: shaders/replace/577248728544d74b.compute.hlsl, shaders/replace/f0c91b4d2578f5bf.compute.hlsl)_
- `90c8703b27` 2026-12-20 15:32 [shader] Merge w2-a18: v051-w2-a18-hlsl-7c1419b5-round2  _(files: shaders/replace/7c1419b5888b6d38.compute.hlsl)_
- `c8c58992bc` 2026-12-20 15:32 [shader] Merge w2-a17: v051-w2-a17-hlsl-df11dcd0-vgpr-opt  _(files: shaders/replace/df11dcd012cd7382.compute.hlsl)_
- `18732eaa0f` 2026-12-20 15:32 [shader] Merge w2-a16: v051-w2-a16-hlsl-34fb51b8-vgpr-opt  _(files: shaders/replace/34fb51b8a0312e82.compute.hlsl)_
- `8081ec8578` 2026-12-20 15:32 [other] Merge w2-a15: v051-w2-a15-app-subrender-jobpool-jitter  _(files: apps/larp/src/jobpool.rs, apps/larp/src/subrender.rs)_
- `4ceff60ab2` 2026-12-20 15:32 [hle] Merge w2-a14: v051-w2-a14-hle-kernel-waits-precision  _(files: crates/larp-hle/src/modules/kernel.rs, crates/larp-hle/src/modules/waits.rs)_
- `4bd844c145` 2026-12-20 15:32 [hle] Merge w2-a13: v051-w2-a13-xmem-placement-hybrid-gunfight  _(files: crates/larp-hle/src/modules/placement.rs, crates/larp-hle/src/modules/xmem.rs, crates/larp-hle/src/modules/xmem/placeholder_tests/wine_sentinel.rs)_
- `e7f873755f` 2026-12-20 15:32 [hle] Merge w2-a12: v051-w2-a12-dstorage-streaming-smoothness  _(files: crates/larp-hle/src/modules/dstorage.rs)_
- `02735eb5e9` 2026-12-20 15:32 [gpu] Merge w2-a11: v051-w2-a11-copyback-copystream-latency  _(files: crates/larp-gpu/src/copyback.rs, crates/larp-gpu/src/copyback/buffers.rs, crates/larp-gpu/src/copyback/readbacks.rs, crates/larp-gpu/src/copyback/readbacks/tests.rs …)_
- `659ff15ed7` 2026-12-20 15:32 [gpu] Merge w2-a10: v051-w2-a10-query-vmcalls-overhead  _(files: crates/larp-gpu/src/query.rs, crates/larp-gpu/src/vmcalls.rs)_
- `dde5c45e92` 2026-12-20 15:32 [gpu] Merge w2-a09: v051-w2-a09-pieces-cardpool-fastpath  _(files: crates/larp-gpu/src/card_pool.rs, crates/larp-gpu/src/pieces.rs)_
- `2620de1a21` 2026-12-20 15:32 [gpu] Merge w2-a08: v051-w2-a08-fillclose-sendprep-hotpath  _(files: crates/larp-gpu/src/fillclose.rs, crates/larp-gpu/src/host/sendprep.rs)_
- `e31c172b0a` 2026-12-20 15:32 [gpu] Merge w2-a07: v051-w2-a07-pipeline-hotlookup-zero-stall  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/make.rs)_
- `59d503ff50` 2026-12-20 15:32 [gpu] Merge w2-a06: v051-w2-a06-cardmem-texheap-smooth-streaming  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/texheap.rs)_
- `dd734a60e7` 2026-12-20 15:32 [gpu] Merge w2-a05: v051-w2-a05-resource-lockfree-reads  _(files: crates/larp-gpu/src/resource.rs)_
- `671969407e` 2026-12-20 15:32 [gpu] Merge w2-a04: v051-w2-a04-heapfeed-direct-stripes  _(files: crates/larp-gpu/src/heapfeed/direct.rs)_
- `90ac93b9ca` 2026-12-20 15:32 [gpu] Merge w2-a03: v051-w2-a03-objdirect-ownedslab-inplace  _(files: crates/larp-gpu/src/ownedslab.rs, crates/larp-gpu/src/shadow/objdirect.rs)_
- `1dcb2a546c` 2026-12-20 15:32 [gpu] Merge w2-a02: v051-w2-a02-slotfree-gunfight-churn  _(files: crates/larp-gpu/src/slotfree.rs)_
- `6ce591710e` 2026-12-20 15:32 [gpu] Merge w2-a01: v051-w2-a01-allocators-zero-reset-stall  _(files: crates/larp-gpu/src/allocators.rs)_
- `55cf3bfb02` 2026-12-20 15:32 [gpu] Merge w2-o7: v051-w2-o7-watch-safecopy-kernel-reads  _(files: crates/larp-gpu/src/safecopy.rs, crates/larp-gpu/src/watch.rs)_
- `74cae48f93` 2026-12-20 15:32 [gpu] Merge w2-o6: v051-w2-o6-thin-zero-stall-worker-pool  _(files: crates/larp-gpu/src/list/thin.rs)_
- `b1246a5152` 2026-12-20 15:32 [gpu] Merge w2-o5: v051-w2-o5-rt-gunfight-completeness-compaction  _(files: crates/larp-gpu/src/rt.rs)_
- `5db8dfa654` 2026-12-20 15:32 [gpu] Merge w2-o4: v051-w2-o4-descriptor-stage-parallel-reads  _(files: crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/descriptor/v2_fast.rs)_
- `463e67e200` 2026-12-20 15:32 [gpu] Merge w2-o3: v051-w2-o3-indirect-clamp-zero-stall  _(files: crates/larp-gpu/src/indirect.rs)_
- `b98e7180f8` 2026-12-20 15:32 [gpu] Merge w2-o2: v051-w2-o2-list-spare-reset-indirect-hotpath  _(files: crates/larp-gpu/src/list.rs)_
- `d130cea39a` 2026-12-20 15:32 [gpu] Merge w2-o1: v051-w2-o1-texevents-lockfree-fastreject  _(files: crates/larp-gpu/src/texevents.rs)_
- `8900678150` 2026-12-20 15:32 [gpu] Merge w2-h5: v051-w2-h5-submitahead-queue-manifest  _(files: crates/larp-gpu/src/perf_flags.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/queue.rs, crates/larp-gpu/src/submitahead.rs)_
- `0ee6be450c` 2026-12-20 15:32 [gpu] Merge w2-h4: v051-w2-h4-bufahead-shadow-gunfight  _(files: crates/larp-gpu/src/bufahead.rs, crates/larp-gpu/src/shadow.rs)_
- `4d3f7ab459` 2026-12-20 15:32 [gpu] Merge w2-h3: v051-w2-h3-twin-ledger-host-refresh  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/host.rs)_
- `8d9498e321` 2026-12-20 15:32 [gpu] Merge w2-h2: v051-w2-h2-descriptor-host-fastmirror  _(files: crates/larp-gpu/src/descriptor/host.rs)_
- `9837a4ca42` 2026-12-20 15:32 [gpu] Merge w2-h1: v051-w2-h1-parallel-heap-pass  _(files: crates/larp-gpu/src/draw.rs)_
- `23606295e8` 2026-12-20 15:31 [gpu] perf(gpu): reuse verified private graphics heap reads and batch write-watch work  _(files: crates/larp-gpu/src/safecopy.rs, crates/larp-gpu/src/watch.rs)_
- `4e9934f752` 2026-12-20 15:30 [gpu] RT: resolve pending BLAS rows at submission and reuse ordered scratch  _(files: crates/larp-gpu/src/rt.rs)_
- `cc322cb63e` 2026-12-20 15:29 [gpu] perf: reject unrelated descriptor slots without texture registry locks  _(files: crates/larp-gpu/src/texevents.rs)_
- `7092aa5a37` 2026-12-20 15:28 [gpu] larp-gpu: cut per-slot heap mirror, WC flush, and copy lookup overhead in descriptor/host.rs  _(files: crates/larp-gpu/src/descriptor/host.rs)_
- `562b0d31e9` 2026-12-20 15:28 [gpu] perf: shard thin back-list reuse and claim takeovers on wake  _(files: crates/larp-gpu/src/list/thin.rs)_
- `5cb6cf22ff` 2026-12-20 15:28 [gpu] larp-gpu: make TwinLedger sound with asked gate and inline per list; optimize defer_refresh_batch and submit prep  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/host.rs)_
- `1ade8a5a12` 2026-12-20 15:27 [gpu] Skip idle query locks at list close and compile out VM phase guard drops  _(files: crates/larp-gpu/src/query.rs, crates/larp-gpu/src/vmcalls.rs)_
- `8d24ec8e07` 2026-12-20 15:27 [gpu] perf(gpu): raise bufahead burst caps and eliminate shadow lookup contention  _(files: crates/larp-gpu/src/bufahead.rs, crates/larp-gpu/src/shadow.rs)_
- `842c911df6` 2026-12-20 15:27 [gpu] perf(gpu): batch small indirect scratch reservations per recording  _(files: crates/larp-gpu/src/indirect.rs)_
- `d695df7f9a` 2026-12-20 15:26 [gpu] Reuse clean host lists on reset and trim command recording overhead  _(files: crates/larp-gpu/src/list.rs)_
- `a864436070` 2026-12-20 15:26 [other] perf: cache remaining subrender work after LPT rotations and trim hook overhead  _(files: apps/larp/src/jobpool.rs, apps/larp/src/subrender.rs)_
- `70ad37542d` 2026-12-20 15:26 [gpu] Keep descriptor release and stage history readers off global locks  _(files: crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/descriptor/v2_fast.rs)_
- `8cda8217a2` 2026-12-20 15:26 [gpu] perf: fold interleaved buffer uploads and trim copyback landing bookkeeping  _(files: crates/larp-gpu/src/copyback.rs, crates/larp-gpu/src/copyback/buffers.rs, crates/larp-gpu/src/copyback/readbacks.rs, crates/larp-gpu/src/copyback/readbacks/tests.rs …)_
- `e1e25ab895` 2026-12-20 15:25 [gpu] perf: recheck object write eligibility and skip full owned slabs  _(files: crates/larp-gpu/src/ownedslab.rs, crates/larp-gpu/src/shadow/objdirect.rs)_
- `a178d454be` 2026-12-20 15:25 [gpu] perf(submitahead,queue,perf_flags,manifest): tune submit-ahead bursts, enable defaults, register W2 flags  _(files: crates/larp-gpu/src/perf_flags.rs, crates/larp-gpu/src/pipeline/manifest.rs, crates/larp-gpu/src/queue.rs, crates/larp-gpu/src/submitahead.rs)_
- `6edf4e942c` 2026-12-20 15:25 [gpu] perf(gpu): parallelize heap_buffers_pass with persistent work-stealing pool and optimize Picks::update  _(files: crates/larp-gpu/src/draw.rs)_
- `45bd135e6f` 2026-12-20 15:24 [hle] hle: bound optional wait polling and skip loader queries for native symbols  _(files: crates/larp-hle/src/modules/kernel.rs, crates/larp-hle/src/modules/waits.rs)_
- `1cafccab1f` 2026-12-20 15:24 [gpu] Cache stable host binds and reuse prewarmed quad pipeline links  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/make.rs)_
- `841bd79bd2` 2026-12-20 15:24 [gpu] perf: batch padded close fills and reuse sendprep planning buffers  _(files: crates/larp-gpu/src/fillclose.rs, crates/larp-gpu/src/host/sendprep.rs)_
- `fbb777c22e` 2026-12-20 15:24 [gpu] perf: pace preventive texture heap scans and reuse frame budget samples  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/texheap.rs)_
- `56c5e87382` 2026-12-20 15:21 [gpu] Track heapfeed copy hazards in 64-byte lines within each page  _(files: crates/larp-gpu/src/heapfeed/direct.rs)_
- `57af20453b` 2026-12-20 15:20 [hle] perf(hle): reduce XMem page tracking overhead and prevent stale title thread priorities  _(files: crates/larp-hle/src/modules/placement.rs, crates/larp-hle/src/modules/xmem.rs, crates/larp-hle/src/modules/xmem/placeholder_tests/wine_sentinel.rs)_
- `767c8b42c8` 2026-12-20 15:20 [gpu] perf: batch deferred view slots by frame and use atomic hold lookups  _(files: crates/larp-gpu/src/slotfree.rs)_
- `97f89bbb77` 2026-12-20 15:20 [gpu] perf: skip out-of-bounds live piece lookups and pack card pool slots with bit masks  _(files: crates/larp-gpu/src/card_pool.rs, crates/larp-gpu/src/pieces.rs)_
- `25aca26c93` 2026-12-20 15:18 [gpu] perf(gpu): borrow published host and twin textures on resource lookups  _(files: crates/larp-gpu/src/resource.rs)_
- `e05e4e283c` 2026-12-20 15:18 [hle] perf: reduce DirectStorage burst queue contention and redundant staging wakes  _(files: crates/larp-hle/src/modules/dstorage.rs)_
- `d33dea5981` 2026-12-20 15:18 [gpu] perf(gpu): reset completed allocators on the submit reaper and share affine surplus  _(files: crates/larp-gpu/src/allocators.rs)_
- `971aa9b3f3` 2026-12-20 15:16 [shader] Tighten fog tap exits and reuse packed material view biases  _(files: shaders/replace/577248728544d74b.compute.hlsl, shaders/replace/f0c91b4d2578f5bf.compute.hlsl)_
- `5aa513b39c` 2026-12-20 15:14 [shader] perf: shorten 7c1419b5 shadow lifetimes and fold guarded comparison loops  _(files: shaders/replace/7c1419b5888b6d38.compute.hlsl)_
- `f49e956f6f` 2026-12-20 15:13 [shader] TAA2 resolve: combine wave votes and shorten flicker live ranges  _(files: shaders/replace/df11dcd012cd7382.compute.hlsl)_
- `73e6878562` 2026-12-20 15:12 [shader] Fold temporal GI material exclusions into one packed lookup  _(files: shaders/replace/34fb51b8a0312e82.compute.hlsl)_
- `8632a934a9` 2026-12-20 15:01 [gpu] perf: revert 8 regressed W1 fullscreen HLSLs and add LARP_THIN_TRACE_MS slow-op trace  _(files: crates/larp-gpu/src/list/thin.rs, shaders/replace/117143a278e9a631.compute.hlsl, shaders/replace/34fb51b8a0312e82.compute.hlsl, shaders/replace/488b12f581b37bfc.compute.hlsl …)_
- `b75f6360e6` 2026-12-20 13:25 [gpu] manifest: classify LARP_THIN_BACKLOG as runtime-only  _(files: crates/larp-gpu/src/pipeline/manifest.rs)_
- `76f678fae9` 2026-12-20 13:24 [gpu] Merge w1-o4: v051-w1-o4-barriers-twin-ledger-shadow-a  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/shadow.rs)_
- `39a4e70a38` 2026-12-20 13:24 [gpu] Merge w1-h5: v051-w1-h5-thin-zerohitch-regions-perfflags  _(files: crates/larp-gpu/src/list/thin.rs, crates/larp-gpu/src/list/thin/adapt.rs, crates/larp-gpu/src/list/thin/cores.rs, crates/larp-gpu/src/perf_flags.rs …)_
- `7f190693eb` 2026-12-20 13:24 [shader] Merge w1-h4: v051-w1-h4-shader-lower-sites  _(files: crates/larp-shader/src/emit/lower.rs, crates/larp-shader/src/emit/shader.rs)_
- `88f9bf8451` 2026-12-20 13:24 [shader] Merge w1-h3: v051-w1-h3-byhash-tunetable-dtvc-trans  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/code.rs, crates/larp-shader/src/emit/by_hash/tune_table.rs)_
- `b1dd80e436` 2026-12-20 13:24 [shader] Merge w1-h2: v051-w1-h2-shader-bitcode-opt-loadvec  _(files: crates/larp-shader/src/emit/bitcode/lds_preload.rs, crates/larp-shader/src/emit/bitcode/load_vec.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/bitcode/opt/bitcode_passes.rs …)_
- `c976163f61` 2026-12-20 13:24 [shader] Merge w1-h1: v051-w1-h1-shader-7c1419b5-gather-classified  _(files: shaders/replace/7c1419b5888b6d38.compute.hlsl)_
- `9e4519172a` 2026-12-20 13:24 [gpu] Merge w1b-a14: v051-w1b-a14-resource-reflex-pacing-dlss-cpu  _(files: crates/larp-gpu/src/pacing.rs, crates/larp-gpu/src/reflex.rs, crates/larp-gpu/src/resource.rs, crates/larp-gpu/src/sharpen.rs)_
- `710f0028ba` 2026-12-20 13:24 [gpu] Batch direct depth twin copies and reuse barrier and shadow storage  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/shadow.rs)_
- `1710a17989` 2026-12-20 13:24 [hle] Merge w1b-a13: v051-w1b-a13-audio-apu-gunfight-cpu  _(files: crates/larp-hle/src/modules/apu.rs, crates/larp-hle/src/modules/audio.rs)_
- `75896d5cc3` 2026-12-20 13:24 [hle] Merge w1b-a11: v051-w1b-a11-dstorage-store-inflate-prefetch  _(files: crates/larp-hle/src/modules/dstorage/inflate_cache.rs, crates/larp-hle/src/modules/dstorage/prefetch.rs, crates/larp-hle/src/modules/dstorage/store.rs)_
- `fb7a6e945e` 2026-12-20 13:24 [shader] Merge w1b-a10: v051-w1b-a10-shaders-density-b1eb-c078  _(files: shaders/replace/0873f80dd84a3c5c.compute.hlsl, shaders/replace/136986812880cead.compute.hlsl, shaders/replace/b1eb5db361c10621.compute.hlsl, shaders/replace/c07823591d4c66c0.compute.hlsl)_
- `7487b0d98f` 2026-12-20 13:24 [shader] Merge w1b-a9: v051-w1b-a9-shaders-clouds-depth-facing  _(files: shaders/replace/02737aba304c298a.compute.hlsl, shaders/replace/07fb4c723c4241ed.compute.hlsl, shaders/replace/32ed072b9f845048.compute.hlsl, shaders/replace/d72397c79be4bd1a.compute.hlsl)_
- `5bae5036c0` 2026-12-20 13:24 [shader] Merge w1b-a8: v051-w1b-a8-shaders-collision-pixel-misc  _(files: shaders/replace/c3f65a5eb6b8cbb3.pixel.hlsl, shaders/replace/caf96a3229145fa6.compute.hlsl, shaders/replace/d9fcb8a4425fc59b.pixel.hlsl)_
- `2f28b23228` 2026-12-20 13:24 [shader] Merge w1b-a7: v051-w1b-a7-shaders-distant-rt-shadows  _(files: shaders/replace/17829ac71aab4e8d.compute.hlsl, shaders/replace/a1b20bc47e3c9597.compute.hlsl, shaders/replace/afeea48bbb9913ad.compute.hlsl, shaders/replace/e8c962358d862e3f.compute.hlsl)_
- `702a3cd4f7` 2026-12-20 13:24 [shader] Merge w1b-a6: v051-w1b-a6-shaders-tiled-cascades  _(files: shaders/replace/191ecaed66eea3b1.compute.hlsl, shaders/replace/922e1d0ee1e19a85.compute.hlsl, shaders/replace/be6ce5d849d51127.compute.hlsl)_
- `697030bb58` 2026-12-20 13:24 [shader] Merge w1b-a5: v051-w1b-a5-shaders-shadow-rays-qtr-eighth  _(files: shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/96ccb14ef981fd85.compute.hlsl, shaders/replace/dbdbf36298727135.compute.hlsl)_
- `519c6ada95` 2026-12-20 13:24 [shader] Merge w1b-a4: v051-w1b-a4-shaders-shadow-rays-full-half  _(files: shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/07c93bfb77fecebb.compute.hlsl)_
- `ef417e8859` 2026-12-20 13:24 [shader] Merge w1b-a3: v051-w1b-a3-shaders-rt-vbuf-binning2  _(files: shaders/replace/381ef16494cc782d.compute.hlsl, shaders/replace/8e5d070d8d4793ea.compute.hlsl, shaders/replace/f607780aa8e502d0.compute.hlsl)_
- `39e9acc59a` 2026-12-20 13:24 [shader] Merge w1b-a2: v051-w1b-a2-shaders-screenprobes-bvh-wide  _(files: shaders/replace/ca91c1392fd098a4.compute.hlsl, shaders/replace/d5f6125b52723fc9.compute.hlsl)_
- `95ae951c01` 2026-12-20 13:24 [shader] Merge w1b-a1: v051-w1b-a1-shaders-lod-lights-shadows  _(files: shaders/replace/1aa247ed3653b616.compute.hlsl, shaders/replace/926c46bab3b86bd6.compute.hlsl, shaders/replace/b0f711280e298008.compute.hlsl)_
- `981d6b9f65` 2026-12-20 13:24 [gpu] Merge w1-a20: v051-w1-a20-pipeline-lookup-residency-watch  _(files: crates/larp-gpu/src/pipeline/created.rs, crates/larp-gpu/src/pipeline/host.rs, crates/larp-gpu/src/residency.rs, crates/larp-gpu/src/watch.rs)_
- `6c3eeeb0c2` 2026-12-20 13:24 [shader] Merge w1-a19: v051-w1-a19-shaders-ptfx-sss-vol  _(files: shaders/replace/2561af9577c47289.compute.hlsl, shaders/replace/940c2635dc1312f4.compute.hlsl, shaders/replace/a10179ab7eda0dc3.compute.hlsl)_
- `dbdadf2370` 2026-12-20 13:24 [shader] Merge w1-a18: v051-w1-a18-shaders-tile-classification  _(files: shaders/replace/b8f3f7979d6bbc50.compute.hlsl, shaders/replace/d3c330847c597f3c.compute.hlsl, shaders/replace/eae3498e6553afa8.compute.hlsl, shaders/replace/ecbdc68c0c21db6f.compute.hlsl)_
- `5a23df18b0` 2026-12-20 13:24 [shader] Merge w1-a17: v051-w1-a17-shaders-proj-decals  _(files: shaders/replace/1f1fbd86759b3da2.compute.hlsl, shaders/replace/b96880482a17f632.compute.hlsl, shaders/replace/c4183d3cbee28e8e.compute.hlsl, shaders/replace/e4a9f58e3acfcf7b.compute.hlsl)_
- `dcb28dae1d` 2026-12-20 13:24 [shader] Merge w1-a16: v051-w1-a16-shaders-irrad-primary-gather  _(files: shaders/replace/a74a0746279f960d.compute.hlsl, shaders/replace/aeb93e0888250bd3.compute.hlsl, shaders/replace/b58eb3ca6ee46427.compute.hlsl)_
- `ad4be5b98f` 2026-12-20 13:24 [shader] Merge w1-a15: v051-w1-a15-shaders-deferred-gather-ppr  _(files: shaders/replace/be1e7049f0bd75d0.compute.hlsl, shaders/replace/be59cd593738e557.compute.hlsl, shaders/replace/c44697c4f620d86e.compute.hlsl)_
- `b57b88f17c` 2026-12-20 13:24 [shader] Merge w1-a14: v051-w1-a14-shaders-screenprobes-mixed  _(files: shaders/replace/9ac4b1d124bf5473.compute.hlsl, shaders/replace/f22a76fcb967ee59.compute.hlsl, shaders/replace/f76abe011ea678b3.compute.hlsl)_
- `187dc1ea0a` 2026-12-20 13:24 [shader] Merge w1-a13: v051-w1-a13-shaders-screenprobes-shared  _(files: shaders/replace/0f9382de73901605.compute.hlsl, shaders/replace/306e8053bb5c7b83.compute.hlsl)_
- `e0fb4bb7f8` 2026-12-20 13:24 [shader] Merge w1-a12: v051-w1-a12-shaders-rt-vbuf-siblings  _(files: shaders/replace/08e50a381bf0a55d.compute.hlsl, shaders/replace/0fa0a1fcb90a8d21.compute.hlsl)_
- `b188127dfc` 2026-12-20 13:24 [shader] Merge w1-a11: v051-w1-a11-shader-6d7fe774-rt-vbuf-bin  _(files: shaders/replace/6d7fe7745ab9c6d8.compute.hlsl)_
- `df5c070386` 2026-12-20 13:24 [shader] Merge w1-a10: v051-w1-a10-shader-488b12f5-reproj-mask  _(files: shaders/replace/488b12f581b37bfc.compute.hlsl)_
- `521e5ced56` 2026-12-20 13:24 [shader] Merge w1-a9: v051-w1-a9-shader-731a3917-composite-layers  _(files: shaders/replace/731a39171b568298.compute.hlsl)_
- `894a3b84ba` 2026-12-20 13:24 [shader] Merge w1-a8: v051-w1-a8-shader-117143a2-bent-cones  _(files: shaders/replace/117143a278e9a631.compute.hlsl)_
- `bb4a878526` 2026-12-20 13:24 [shader] Merge w1-a7: v051-w1-a7-shader-6318f669-composite-nmb  _(files: shaders/replace/6318f669e4f17d65.pixel.hlsl)_
- `0f8fc6c035` 2026-12-20 13:24 [shader] Merge w1-a6: v051-w1-a6-shader-8cb27ccf-probe-oct  _(files: shaders/replace/8cb27ccf2d50c606.compute.hlsl)_
- `4e3c76c0a9` 2026-12-20 13:24 [shader] Merge w1-a5: v051-w1-a5-shader-57724872-vol-upsample  _(files: shaders/replace/577248728544d74b.compute.hlsl)_
- `4707576d88` 2026-12-20 13:23 [shader] Merge w1-a4: v051-w1-a4-shader-f0c91b4d-matmasks  _(files: shaders/replace/f0c91b4d2578f5bf.compute.hlsl)_
- `dbf291ec1c` 2026-12-20 13:23 [shader] Merge w1-a3: v051-w1-a3-shader-df11dcd0-taa2  _(files: shaders/replace/df11dcd012cd7382.compute.hlsl)_
- `31753bdbb1` 2026-12-20 13:23 [shader] Merge w1-a2: v051-w1-a2-shader-34fb51b8-temporal-gi  _(files: shaders/replace/34fb51b8a0312e82.compute.hlsl)_
- `38a1274254` 2026-12-20 13:23 [shader] Merge w1-a1: v051-w1-a1-shader-2dc364df-probe-gi  _(files: shaders/replace/2dc364df5d3278b8.compute.hlsl)_
- `9ad1275801` 2026-12-20 13:23 [gpu] Merge w1-o7: v051-w1-o7-cpu-scheduling-waits-pso-stutter-a  _(files: apps/larp/src/hooks.rs, apps/larp/src/subrender.rs, apps/larp/src/title_opt.rs, crates/larp-gpu/src/pipeline/make.rs …)_
- `fb83ad52d4` 2026-12-20 13:23 [gpu] Merge w1-o6: v051-w1-o6-descriptors-heapfeed-indirect-a  _(files: crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/heapfeed.rs …)_
- `2eceff0b84` 2026-12-20 13:23 [gpu] Merge w1-o5: v051-w1-o5-vram-diet-streaming-smoothness-b  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/cardmem/trim.rs, crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/ownedslab.rs …)_
- `7f4142dade` 2026-12-20 13:23 [gpu] Merge w1-o3: v051-w1-o3-rt-blas-tlas-compaction-vram-a  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/rt.rs, crates/larp-gpu/src/sparse.rs)_
- `272788b469` 2026-12-20 13:23 [gpu] Merge w1-o2: v051-w1-o2-queue-submit-between-lists-a  _(files: crates/larp-gpu/src/fence.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/queue.rs)_
- `01457ed88d` 2026-12-20 13:23 [gpu] Merge w1-o1: v051-w1-o1-inline-draw-list-hotpath-a  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/list.rs, crates/larp-gpu/src/list/v2_bind.rs)_
- `aab7a8d197` 2026-12-20 13:21 [gpu] Reduce inline command-list setup and redundant draw bindings  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/list.rs, crates/larp-gpu/src/list/v2_bind.rs)_
- `dfd35e59dd` 2026-12-20 13:20 [gpu] Trim cold mip caches earlier and reduce texture streaming contention  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/cardmem/trim.rs, crates/larp-gpu/src/mips.rs, crates/larp-gpu/src/ownedslab.rs …)_
- `af7bb497bd` 2026-12-20 13:19 [gpu] Reduce D3D12 queue contention and bound fence waits to published work  _(files: crates/larp-gpu/src/fence.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/queue.rs)_
- `802685bb35` 2026-12-20 13:16 [gpu] Keep gameplay PSO bursts below normal and reduce render and streaming contention  _(files: apps/larp/src/hooks.rs, apps/larp/src/subrender.rs, apps/larp/src/title_opt.rs, crates/larp-gpu/src/pipeline/make.rs …)_
- `444ce187e3` 2026-12-20 13:15 [gpu] Batch descriptor copies and heap uploads, index indirect dispatch bounds  _(files: crates/larp-gpu/src/descriptor.rs, crates/larp-gpu/src/descriptor/host.rs, crates/larp-gpu/src/descriptor/stage.rs, crates/larp-gpu/src/heapfeed.rs …)_
- `de17e3f010` 2026-12-20 13:15 [shader] Tune top unreplaced Downtown Vice City shaders on NVIDIA Wave32  _(files: crates/larp-shader/src/emit/by_hash.rs, crates/larp-shader/src/emit/by_hash/code.rs, crates/larp-shader/src/emit/by_hash/tune_table.rs)_
- `637a8925a0` 2026-12-20 13:14 [gpu] Pack compact BLAS separately and batch RT build preparation  _(files: crates/larp-gpu/src/bvh.rs, crates/larp-gpu/src/rt.rs, crates/larp-gpu/src/sparse.rs)_
- `036c3fd581` 2026-12-20 13:10 [shader] Reduce distant LOD shadow query overhead and pack water shader loads  _(files: shaders/replace/1aa247ed3653b616.compute.hlsl, shaders/replace/926c46bab3b86bd6.compute.hlsl, shaders/replace/b0f711280e298008.compute.hlsl)_
- `9c7bb08837` 2026-12-20 13:09 [shader] larp-shader: optimize Wave32 lowering, mesh prologue, and heap handle clamps  _(files: crates/larp-shader/src/emit/lower.rs, crates/larp-shader/src/emit/shader.rs)_
- `88ac6ac1b8` 2026-12-20 13:06 [gpu] Cache GPU addresses and sharpen metadata, streamline texture lookups and frame pacing  _(files: crates/larp-gpu/src/pacing.rs, crates/larp-gpu/src/reflex.rs, crates/larp-gpu/src/resource.rs, crates/larp-gpu/src/sharpen.rs)_
- `54a80e4c26` 2026-12-20 13:06 [shader] Vectorize V-buffer and shadow trace loads and simplify wave bin counts  _(files: shaders/replace/381ef16494cc782d.compute.hlsl, shaders/replace/8e5d070d8d4793ea.compute.hlsl, shaders/replace/f607780aa8e502d0.compute.hlsl)_
- `209c58701e` 2026-12-20 13:06 [hle] Streamline unity-pitch APU conversion, PCM transfers and XMA flag updates  _(files: crates/larp-hle/src/modules/apu.rs, crates/larp-hle/src/modules/audio.rs)_
- `22ae75f107` 2026-12-20 13:06 [shader] Vectorize adjacent tiled cascade shadow reads and reuse table 1 entry 7  _(files: shaders/replace/191ecaed66eea3b1.compute.hlsl, shaders/replace/922e1d0ee1e19a85.compute.hlsl, shaders/replace/be6ce5d849d51127.compute.hlsl)_
- `7646c8a52a` 2026-12-20 13:05 [shader] Vectorize contiguous raw SRV reads in three shadow ray passes  _(files: shaders/replace/0e64f14fae060d04.compute.hlsl, shaders/replace/96ccb14ef981fd85.compute.hlsl, shaders/replace/dbdbf36298727135.compute.hlsl)_
- `ff4b9ef525` 2026-12-20 13:05 [hle] Batch DirectStorage index probes and trim inflate and prefetch cache overhead  _(files: crates/larp-hle/src/modules/dstorage/inflate_cache.rs, crates/larp-hle/src/modules/dstorage/prefetch.rs, crates/larp-hle/src/modules/dstorage/store.rs)_
- `9260256226` 2026-12-20 13:05 [shader] Simplify screen probe BVH candidate decisions in Shared and Mixed  _(files: shaders/replace/ca91c1392fd098a4.compute.hlsl, shaders/replace/d5f6125b52723fc9.compute.hlsl)_
- `323aebbfb6` 2026-12-20 13:04 [shader] Simplify signed shadow tile addressing and coalesce shader reads  _(files: shaders/replace/0873f80dd84a3c5c.compute.hlsl, shaders/replace/136986812880cead.compute.hlsl, shaders/replace/b1eb5db361c10621.compute.hlsl, shaders/replace/c07823591d4c66c0.compute.hlsl)_
- `93e3401a96` 2026-12-20 13:04 [shader] Vectorize bounded raw reads in Full and Half RT shadow rays  _(files: shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/07c93bfb77fecebb.compute.hlsl)_
- `8df9162238` 2026-12-20 13:04 [shader] Reduce distant shadow descriptor math and group adjacent raw reads  _(files: shaders/replace/17829ac71aab4e8d.compute.hlsl, shaders/replace/a1b20bc47e3c9597.compute.hlsl, shaders/replace/afeea48bbb9913ad.compute.hlsl, shaders/replace/e8c962358d862e3f.compute.hlsl)_
- `9d0077cae1` 2026-12-20 13:03 [shader] Hoist ClosestDepth record reads, coalesce ray loads and pack facing masks  _(files: shaders/replace/02737aba304c298a.compute.hlsl, shaders/replace/07fb4c723c4241ed.compute.hlsl, shaders/replace/32ed072b9f845048.compute.hlsl, shaders/replace/d72397c79be4bd1a.compute.hlsl)_
- `7b7fdb48f3` 2026-12-20 13:03 [gpu] perf(thin,regions,perf_flags): demand-priority & bounded thin queues, regions fast paths, flag audit  _(files: crates/larp-gpu/src/list/thin.rs, crates/larp-gpu/src/list/thin/adapt.rs, crates/larp-gpu/src/list/thin/cores.rs, crates/larp-gpu/src/perf_flags.rs …)_
- `ac1f17aed4` 2026-12-20 13:02 [shader] Vectorize collision and depth-slice buffer reads and reuse terrain constants  _(files: shaders/replace/c3f65a5eb6b8cbb3.pixel.hlsl, shaders/replace/caf96a3229145fa6.compute.hlsl, shaders/replace/d9fcb8a4425fc59b.pixel.hlsl)_
- `4527c346ec` 2026-12-20 13:02 [shader] perf(shader): optimize 7c1419b5888b6d38 gather ray-march compute shader  _(files: shaders/replace/7c1419b5888b6d38.compute.hlsl)_
- `da2e884ad5` 2026-12-20 13:01 [shader] perf(larp-shader): widen static load vec, extend range/known-bits, exact ALU/FMad/DOM_LOADS opts  _(files: crates/larp-shader/src/emit/bitcode/lds_preload.rs, crates/larp-shader/src/emit/bitcode/load_vec.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/bitcode/opt/bitcode_passes.rs …)_
- `34a52b7e9f` 2026-12-20 13:00 [gpu] Reduce first-draw contention, batch residency work and streamline write-watch scans  _(files: crates/larp-gpu/src/pipeline/created.rs, crates/larp-gpu/src/pipeline/host.rs, crates/larp-gpu/src/residency.rs, crates/larp-gpu/src/watch.rs)_
- `2cb94763c6` 2026-12-20 12:53 [shader] Reduce raw loads and bounded address work in 6d7fe774 ray binning  _(files: shaders/replace/6d7fe7745ab9c6d8.compute.hlsl)_
- `598fb32c95` 2026-12-20 12:53 [shader] perf(shaders): scan raster classes by wave and hoist water record clamps  _(files: shaders/replace/b8f3f7979d6bbc50.compute.hlsl, shaders/replace/d3c330847c597f3c.compute.hlsl, shaders/replace/eae3498e6553afa8.compute.hlsl, shaders/replace/ecbdc68c0c21db6f.compute.hlsl)_
- `4fe12b852e` 2026-12-20 12:52 [shader] Reduce GatherVBuffer raw loads and integer address work  _(files: shaders/replace/a74a0746279f960d.compute.hlsl, shaders/replace/aeb93e0888250bd3.compute.hlsl, shaders/replace/b58eb3ca6ee46427.compute.hlsl)_
- `08dd59d448` 2026-12-20 12:52 [shader] Reduce sprite atlas raw loads and simplify probe and volume math  _(files: shaders/replace/2561af9577c47289.compute.hlsl, shaders/replace/940c2635dc1312f4.compute.hlsl, shaders/replace/a10179ab7eda0dc3.compute.hlsl)_
- `f43e5d028b` 2026-12-20 12:51 [shader] Vectorize bounded screen-probe grid reads and simplify search guards  _(files: shaders/replace/9ac4b1d124bf5473.compute.hlsl, shaders/replace/f22a76fcb967ee59.compute.hlsl, shaders/replace/f76abe011ea678b3.compute.hlsl)_
- `97a6983b10` 2026-12-20 12:51 [shader] Reduce descriptor reads and LDS traffic in DeferredGather and PPR  _(files: shaders/replace/be1e7049f0bd75d0.compute.hlsl, shaders/replace/be59cd593738e557.compute.hlsl, shaders/replace/c44697c4f620d86e.compute.hlsl)_
- `e77dce8186` 2026-12-20 12:51 [shader] Reduce VBuffer descriptor reads and pack adjacent raw SRV loads  _(files: shaders/replace/08e50a381bf0a55d.compute.hlsl, shaders/replace/0fa0a1fcb90a8d21.compute.hlsl)_
- `6cae6f32a5` 2026-12-20 12:51 [shader] Reduce projected decal resolve and classification work  _(files: shaders/replace/1f1fbd86759b3da2.compute.hlsl, shaders/replace/b96880482a17f632.compute.hlsl, shaders/replace/c4183d3cbee28e8e.compute.hlsl, shaders/replace/e4a9f58e3acfcf7b.compute.hlsl)_
- `3d8871c58a` 2026-12-20 12:51 [shader] Reduce bent-cone history errors over depth endpoints  _(files: shaders/replace/117143a278e9a631.compute.hlsl)_
- `888fd25793` 2026-12-20 12:50 [shader] Reuse ScreenProbes BVH descriptor slots and simplify aligned reads  _(files: shaders/replace/0f9382de73901605.compute.hlsl, shaders/replace/306e8053bb5c7b83.compute.hlsl)_
- `71ee55dc0f` 2026-12-20 12:50 [shader] Reduce GI reservoir selection and radiance output work in 2dc364df  _(files: shaders/replace/2dc364df5d3278b8.compute.hlsl)_
- `f0101f53c3` 2026-12-20 12:50 [shader] Skip redundant water depth and unused camera work in GenerateMaterialMasks  _(files: shaders/replace/f0c91b4d2578f5bf.compute.hlsl)_
- `ee5c045e5b` 2026-12-20 12:50 [shader] Reduce probe tile live ranges and skip zero-weight hit tests  _(files: shaders/replace/8cb27ccf2d50c606.compute.hlsl)_
- `b9bcee419b` 2026-12-20 12:50 [shader] Reduce temporal GI roughness decoding and packed radiance clamps  _(files: shaders/replace/34fb51b8a0312e82.compute.hlsl)_
- `03f74d616b` 2026-12-20 12:49 [shader] Reuse fog user data and select the sky intersection depth  _(files: shaders/replace/577248728544d74b.compute.hlsl)_
- `63f76baa26` 2026-12-20 12:49 [shader] TAA2 resolve: fold flicker square rejection into neighbour votes  _(files: shaders/replace/df11dcd012cd7382.compute.hlsl)_
- `b4719cf803` 2026-12-20 12:49 [shader] Simplify 488b12f5 tile addressing and depth bounds check  _(files: shaders/replace/488b12f581b37bfc.compute.hlsl)_
- `eb2c502b98` 2026-12-20 12:49 [shader] Flatten short per-pixel guards in CompositeNMB 6318f669  _(files: shaders/replace/6318f669e4f17d65.pixel.hlsl)_
- `592c932c1e` 2026-12-20 12:48 [shader] Trim jitter and noise indexing in 731a3917 composite  _(files: shaders/replace/731a39171b568298.compute.hlsl)_

## larp-more-better/larp-more-better — 2 new code commit(s) (compare-failed:TimeoutError: The read operation timed out)

- `82a3657af3` 2026-12-21 08:27 [gpu] Release larp-more-better v0.8.1 (engine ec5b73a, launcher 258ed19)  _(files: apps/larp/src/main.rs, apps/larp/src/mods.rs, apps/larp/src/nvprofile.rs, apps/larp/src/run.rs …)_
- `b72e757d06` 2026-12-20 22:05 [core] Release larp-more-better v0.8.0 (engine 4f79012, launcher f2d40e6)  _(files: apps/larp/Cargo.toml, apps/larp/src/advisor.rs, apps/larp/src/bench_route.rs, apps/larp/src/first_person_fov.rs …)_

## JaxeMaster/Jaxe — 33 new code commit(s) (compare)

- `6282ec2a47` 2026-12-20 01:14 [shader] fix(shaders): read the ray-traced local shadow atlas as the lighting expects, and keep every tile in the denoiser's list  _(files: crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/by_hash/lit_shadow_bytes.rs, crates/jaxe-shader/src/emit/lower.rs, shaders/replace/002e93a6cc2aa355.compute.hlsl …)_
- `011b3bfda9` 2026-12-20 07:25 [shader] fix(shaders): keep RX 6000 shadow formats and cache keys in sync  _(files: crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-shader/key-sources/v2026.12.19.2/emit/lower.rs.txt, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `e701899fc9` 2026-12-20 09:52 [other] feat(ultrawide): merge resolutions and stabilize FOV  _(files: apps/jaxe/src/hooks.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/lib.rs …)_
- `df84443848` 2026-12-20 10:38 [other] fix(antilag): add opt-in hang guard  _(files: crates/jaxe-gpu/src/antilag.rs)_
- `f1c062b1e1` 2026-12-20 10:44 [other] test(benchmark): add A/B summary comparison  _(files: tools/compare_perf.ps1)_
- `b720fac062` 2026-12-20 11:20 [other] fix(antilag): keep the driver off after repeated frame delays  _(files: crates/jaxe-gpu/src/antilag.rs)_
- `19c80bc269` 2026-12-20 11:20 [other] fix(benchmark): read launcher laps and compare the middle samples  _(files: tools/compare_perf.ps1, tools/test_compare_perf.ps1)_
- `0bc409c8dc` 2026-12-20 11:20 [shader] fix(shaders): reject stale shadow bytecode before switching formats  _(files: apps/jaxe/Cargo.toml, apps/jaxe/build.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/README.md)_
- `7753b4be16` 2026-12-20 16:58 [other] fix(ultrawide): route display choices and connect camera scaling  _(files: apps/jaxe/src/run.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/lib.rs …)_
- `c92dc74e58` 2026-12-20 17:35 [other] fix(ultrawide): adjust the gameplay viewport without accumulating zoom  _(files: apps/jaxe/src/run.rs, crates/jaxe-hle/src/fov.rs, crates/jaxe-hle/src/mousehook.rs, crates/jaxe-hle/src/settings/menu.rs …)_
- `c7c88a6f9b` 2026-12-20 17:38 [other] fix(launcher): expose camera scale on the native slider  _(files: tools/test_launcher_turkish.ps1)_
- `46961e4d05` 2026-12-20 18:08 [other] feat(hud): reorder F9 panels and show CPU before GPU in the strip  _(files: crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-gpu/src/overlay/threads.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `22e4e9a6e8` 2026-12-20 18:12 [other] fix(benchmark): compare launcher summaries and retain valid fields (#380)  _(files: tools/compare_perf.ps1, tools/test_compare_perf.ps1)_
- `23db6dfef1` 2026-12-20 18:19 [other] fix(antilag): stop updates after repeated driver stalls (#378)  _(files: crates/jaxe-gpu/src/antilag.rs, crates/jaxe-gpu/src/overlay/perf.rs, crates/jaxe-hle/src/settings.rs)_
- `4fed5d81e2` 2026-12-20 18:30 [shader] fix(shaders): preserve local shadow tiles and lighting visibility (#364)  _(files: apps/jaxe/Cargo.toml, apps/jaxe/build.rs, crates/jaxe-gpu/src/shader_replace.rs, crates/jaxe-shader/key-sources/v2026.12.19.2/emit/lower.rs.txt …)_
- `135e316f0a` 2026-12-20 22:16 [other] fix(formats): keep the full mip chain in each cloud texture slab  _(files: crates/jaxe-formats/src/texture.rs, crates/jaxe-gpu/src/texevents.rs)_
- `4a53ed8524` 2026-12-20 22:16 [other] feat(settings): expose volumetric raymarch quality in F10  _(files: crates/jaxe-game/src/settings.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `0a067c250c` 2026-12-20 22:18 [other] fix(shader): add an opt-in LOD workaround for RX 7900 XT hangs  _(files: crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `c21cedbc49` 2026-12-20 23:00 [other] fix(shader): stabilize fog history and preserve AMD tile coordinates  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/halves.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-gpu/src/pipeline/host/fog_tests.rs …)_
- `e80dffaefa` 2026-12-20 23:43 [other] feat(gpu): adapt texture streaming to VRAM pressure and paging stalls  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/cardmem/auto.rs, crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/heaps/copies.rs …)_
- `f24c8c4dbd` 2026-12-20 23:47 [other] feat(graphics): add the native PS5 Pro console profile  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `846cc49f01` 2026-12-20 23:49 [other] Merge pull request #431 from JaxeMaster/feat/ps5-pro-profile  _(files: apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/run.rs, crates/jaxe-game/src/hooks.rs …)_
- `6178bbb10b` 2026-12-21 00:09 [other] feat(input): rebindable GTA V-style aircraft keys  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `b3133b13e8` 2026-12-21 00:21 [shader] feat(gpu): reduce speckling beneath moving vehicles  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/README.md, shaders/replace/fast-cs/34fb51b8a0312e82.compute.hlsl …)_
- `4658c68230` 2026-12-21 00:36 [shader] feat(gpu): enable motion denoising by default  _(files: crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/README.md, tools/test_lighting_launcher.ps1)_
- `52b5aa14fa` 2026-12-21 00:38 [shader] Merge pull request #433 from JaxeMaster/feat/reduce-moving-shadow-speckles  _(files: apps/jaxe/build.rs, crates/jaxe-gpu/src/shader_replace.rs, shaders/replace/README.md, shaders/replace/fast-cs/34fb51b8a0312e82.compute.hlsl …)_
- `a2939e76ae` 2026-12-21 00:39 [other] Merge pull request #418 from JaxeMaster/fix/improve-blocky-clouds  _(files: crates/jaxe-formats/src/texture.rs, crates/jaxe-game/src/settings.rs, crates/jaxe-gpu/src/texevents.rs, crates/jaxe-hle/src/settings/menu.rs)_
- `1a4be61702` 2026-12-21 00:39 [other] Merge pull request #419 from JaxeMaster/fix/amd-lod-dither  _(files: crates/jaxe-gpu/src/pipeline.rs, crates/jaxe-shader/src/emit/by_hash.rs, crates/jaxe-shader/src/emit/mod.rs, crates/jaxe-shader/src/key_sources.rs …)_
- `dbf556b793` 2026-12-21 00:39 [other] Merge pull request #430 from JaxeMaster/feat/adaptive-vram  _(files: crates/jaxe-gpu/src/cardmem.rs, crates/jaxe-gpu/src/cardmem/auto.rs, crates/jaxe-gpu/src/heaps.rs, crates/jaxe-gpu/src/heaps/copies.rs …)_
- `286c459923` 2026-12-21 00:39 [shader] Merge main into fix/volumetric-fog-history  _(files: apps/jaxe/build.rs, apps/jaxe/src/hooks.rs, apps/jaxe/src/main.rs, apps/jaxe/src/run.rs …)_
- `ff1979df29` 2026-12-21 00:40 [other] Merge pull request #428 from JaxeMaster/fix/volumetric-fog-history  _(files: crates/jaxe-gpu/src/draw.rs, crates/jaxe-gpu/src/halves.rs, crates/jaxe-gpu/src/pipeline/host.rs, crates/jaxe-gpu/src/pipeline/host/fog_tests.rs …)_
- `ab83e2ceaf` 2026-12-21 00:42 [other] Merge pull request #432 from xarty-develop/feat/gta5-aircraft-keys  _(files: crates/jaxe-hle/src/modules/gameinput/mnk.rs, crates/jaxe-hle/src/modules/gameinput/native_mouse.rs)_
- `f5d13d7d46` 2026-12-21 01:00 [other] feat(shader): enable fog corrections by default  _(files: crates/jaxe-gpu/src/pipeline/host/fog_tests.rs, crates/jaxe-shader/src/emit/by_hash/fog_fix.rs, crates/jaxe-shader/tests/fog_reconstruction.rs, tools/test_lighting_launcher.ps1)_

## gabztoo/LumeGX-RDNA1 — 91 new code commit(s) (compare-failed:TimeoutError: The read operation timed out)

- `70b2692348` 2026-12-21 07:22 [other] Merge pull request #175 from icyFri/trial/beta2  _(files: apps/larp-launcher/Cargo.toml, apps/larp-launcher/assets/airwaves.jpg, apps/larp-launcher/assets/airwaves.png, apps/larp-launcher/assets/coast.png …)_
- `d8bef12c06` 2026-12-21 07:08 [other] launcher: LUMEGX on the front page in place of the game's name  _(files: apps/larp-launcher/src/vista.rs)_
- `647d6e13a3` 2026-12-21 07:08 [other] launcher: logs are sent only after the player says yes  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/settings.rs, apps/larp-launcher/src/support.rs, apps/larp-launcher/src/ui.rs …)_
- `b40cb5468d` 2026-12-21 07:05 [other] launcher: its own updates come from the project's repository again  _(files: apps/larp-launcher/src/update.rs)_
- `7034e57f36` 2026-12-21 06:15 [other] hero: drop the two fonts the launcher never draws with  _(files: crates/lumegx-hero/README.md, crates/lumegx-hero/assets/fonts/Anton-Regular.ttf, crates/lumegx-hero/assets/fonts/Inter-Variable.ttf, crates/lumegx-hero/assets/fonts/OFL-Anton.txt …)_
- `37e68db436` 2026-12-21 06:15 [other] hero: the readme describes the crate as it is in this repo  _(files: crates/lumegx-hero/README.md, crates/lumegx-hero/src/assets.rs)_
- `798d040d79` 2026-12-21 06:05 [other] launcher (trial): the logs card's English answer is "No"  _(files: apps/larp-launcher/src/texts.rs)_
- `0745f19c34` 2026-12-21 06:00 [other] launcher (trial): Chinese "Opt out" says not taking part  _(files: apps/larp-launcher/src/texts_more.rs)_
- `ed1f00d4ec` 2026-12-21 05:58 [other] launcher (trial): the music a little quieter  _(files: apps/larp-launcher/src/settings.rs, apps/larp-launcher/src/vista.rs)_
- `f1a818bffb` 2026-12-21 05:55 [other] launcher (trial): the logs question as a card on Home, with a heart  _(files: apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/texts_more.rs, apps/larp-launcher/src/vista.rs)_
- `7750e5613f` 2026-12-21 05:39 [other] launcher (trial): no "New" marks for a new player, nor once the launcher moves on  _(files: apps/larp-launcher/src/highlights.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/ui.rs)_
- `7a64e2198b` 2026-12-21 05:29 [other] launcher (trial): fit to 1.0.9-beta2  _(files: apps/larp-launcher/src/highlights.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/texts_more.rs)_
- `5d5130af1e` 2026-12-21 05:21 [other] launcher (trial): idle exhaust comes back towards us; updates from the community fork  _(files: apps/larp-launcher/src/update.rs, apps/larp-launcher/src/vista.rs, crates/lumegx-hero/src/hero.rs, crates/lumegx-hero/src/motion.rs)_
- `d760ddece3` 2026-12-21 05:21 [other] launcher: "Support us with automated logs", and full crashes found at start  _(files: apps/larp-launcher/src/community.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/main.rs, apps/larp-launcher/src/services.rs …)_
- `268bb08cf1` 2026-12-21 05:19 [other] larp: LZMA for the logs that deflate leaves large  _(files: apps/larp/Cargo.toml, apps/larp/src/ziplogs.rs)_
- `aca0cd944f` 2026-12-21 05:19 [other] launcher: put the logs' zip on the clipboard for the report form  _(files: apps/larp-launcher/Cargo.toml, apps/larp-launcher/src/paths.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/ui.rs)_
- `0b42cae95f` 2026-12-21 05:19 [other] larp: compress the logs' zip and strip the player's names in any form  _(files: apps/larp/Cargo.toml, apps/larp/src/ziplogs.rs)_
- `090d681cfc` 2026-12-21 05:19 [other] launcher (trial): the animated front page, sound, ten languages and a lighter feel  _(files: apps/larp-launcher/Cargo.toml, apps/larp-launcher/assets/airwaves.jpg, apps/larp-launcher/assets/airwaves.png, apps/larp-launcher/assets/coast.png …)_
- `3ac634a678` 2026-12-21 05:17 [other] launcher: the launcher's own larp.exe helpers no longer count as the game  _(files: apps/larp-launcher/src/paths.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/system.rs)_
- `524e2b77b5` 2026-12-21 05:17 [other] launcher: retire the Lab, keeping a way home for Lab saves  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/lab.rs, apps/larp-launcher/src/lab_ui.rs, apps/larp-launcher/src/news.rs …)_
- `ebbd1df371` 2026-12-21 05:17 [other] launcher: keep a controls.ini saved as ANSI or Unicode instead of wiping it  _(files: apps/larp-launcher/src/play.rs)_
- `ff49fed2c9` 2026-12-21 05:17 [other] launcher: PLAY no longer crashes on an accented line in the game's settings  _(files: apps/larp-launcher/src/play.rs)_
- `c35d9fc8c4` 2026-12-21 05:17 [other] launcher: never leave a settings file empty after a crash or power cut  _(files: apps/larp-launcher/src/paths.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/settings.rs)_
- `f9643e0f1f` 2026-12-21 05:16 [other] launcher: show the logs' zip in Explorer when the folder name has a space  _(files: apps/larp-launcher/src/paths.rs)_
- `84ae04ce6d` 2026-12-21 05:16 [other] launcher: clear the shader cache without freezing the window  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/ui.rs)_
- `c935be63f6` 2026-12-21 05:16 [other] launcher: remove the 80 MB each game update left behind  _(files: apps/larp-launcher/src/recovery.rs, apps/larp-launcher/src/update.rs)_
- `cef77d0256` 2026-12-21 05:16 [other] launcher: give up on a dead connection in seconds, not minutes  _(files: crates/larp-net/src/lib.rs)_
- `7d51dd3c06` 2026-12-21 05:16 [other] launcher: sleep while the game it started runs, look less often otherwise  _(files: apps/larp-launcher/src/lab_ui.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/ui.rs)_
- `466f61245a` 2026-12-21 05:16 [other] launcher: name replaced DLLs in the bug report it fills in  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/ui.rs)_
- `446b403639` 2026-12-21 05:16 [other] launcher: say when a fetched DLL was replaced by another build  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/ui.rs)_
- `9c79e95bf9` 2026-12-21 05:15 [other] launcher: the leftover-DLSS test without the removed metrics timestamp  _(files: apps/larp-launcher/src/play.rs)_
- `2429eac329` 2026-12-21 05:15 [other] launcher: let the UI tests pass in a debug build  _(files: apps/larp-launcher/src/center.rs, apps/larp-launcher/src/highlights.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/lab_ui.rs)_
- `4a5340596b` 2026-12-21 05:15 [other] launcher: keep FSR 3x/4x picked in F10 instead of writing it back over  _(files: apps/larp-launcher/src/play.rs)_
- `2d9b6ab380` 2026-12-21 05:15 [other] launcher: attach the zip zip-logs just made, never an older one  _(files: apps/larp-launcher/src/services.rs)_
- `eb5cef298b` 2026-12-21 05:15 [other] launcher: name the upscaler's Off choice and point Preset K to the right page  _(files: apps/larp-launcher/src/texts.rs, apps/larp-launcher/src/ui.rs)_
- `bb36c38785` 2026-12-21 05:14 [other] launcher: report a problem without a crash, through the bug report form  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/services.rs, apps/larp-launcher/src/system.rs, apps/larp-launcher/src/texts.rs …)_
- `5c6b641f52` 2026-12-21 05:13 [other] launcher: frame generation on AMD no longer ends up on DLSS  _(files: apps/larp-launcher/src/play.rs)_
- `ee27562c56` 2026-12-21 05:13 [other] launcher: a leftover NVIDIA DLSS DLL no longer overrides HelixSR  _(files: apps/larp-launcher/src/play.rs)_
- `2be6d51458` 2026-12-21 05:13 [other] launcher: count only NVIDIA cards that are in the PC now  _(files: apps/larp-launcher/Cargo.toml, apps/larp-launcher/src/system.rs)_
- `a5a48ea52f` 2026-12-21 04:35 [core] Merge pull request #172 from gabztoo/lumegx-1.0.9-beta2  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/highlights.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/lab.rs …)_
- `0449e226fa` 2026-12-21 04:04 [core] Docs and a test: four switches documented, a stale mention removed, the scene-pass test reads only the executable LARP_TITLE_EXE names  _(files: crates/larp-game/src/hooks.rs)_
- `a6e1f7169e` 2026-12-21 04:04 [gpu] Screen probes: uncovered ground takes its neighbours' light history behind the resolve (LARP_PROBE_HISTORY_FILL, on without ray queries; 0 leaves it o  _(files: crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/histfill.rs …)_
- `12c21de3fa` 2026-12-20 22:43 [gpu] Branches on a negated condition rewritten by default on AMD cards  _(files: crates/larp-gpu/src/shader_cache.rs, crates/larp-shader/src/emit/key.rs, crates/larp-shader/src/emit/mod.rs, crates/larp-shader/translation-manifest.txt)_
- `a87f7577b2` 2026-12-20 22:30 [other] Package: the HelixSR FSR folder is bundled where present  _(files: tools/rat-speed/package.ps1)_
- `558a6cd2e8` 2026-12-20 21:16 [other] Launcher: dead switches, keys, texts and docs rows removed; mesh switches' off fixed  _(files: apps/larp-launcher/src/highlights.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/lab.rs, apps/larp-launcher/src/main.rs …)_
- `17e5e24d34` 2026-12-20 21:16 [gpu] Simple light only without ray queries (LARP_SCREEN_PROBES_LIGHT)  _(files: crates/larp-gpu/src/screenprobes/simple.rs)_
- `9082d3ec91` 2026-12-20 21:16 [gpu] Let caches go when Windows' commit left is low (LARP_COMMIT_PRESSURE)  _(files: crates/larp-gpu/src/commitmem.rs, crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/hostmem.rs, crates/larp-gpu/src/lib.rs …)_
- `81524b17a6` 2026-12-20 21:16 [gpu] Reserve the card's budget for the process on small cards (LARP_VRAM_RESERVE)  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/hostmem.rs)_
- `a6377679cb` 2026-12-20 21:16 [gpu] Card heaps of placed buffers 32 MB on small cards (LARP_SMALL_HEAPS)  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/hostmem.rs)_
- `f249c36064` 2026-12-20 20:22 [gpu] Pipelines: shadow-map draws wait up to 250 ms a frame for their pipeline  _(files: crates/larp-gpu/src/pipeline/make.rs)_
- `911c25b62e` 2026-12-20 20:22 [gpu] Barriers: a global barrier after the distant windows' culling dispatch  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/draw.rs)_
- `a9c6665f46` 2026-12-20 20:22 [gpu] Shader replacements: a committed ray query hit is read only behind its hit test  _(files: crates/larp-gpu/src/shader_replace.rs, shaders/replace/02737aba304c298a.compute.hlsl, shaders/replace/306e8053bb5c7b83.compute.hlsl, shaders/replace/3592426e3e9142d8.compute.hlsl …)_
- `cce5d56712` 2026-12-20 20:00 [gpu] Launcher defaults: recording threads slider, batch 128, auto streaming budget  _(files: apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/lab.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/settings.rs …)_
- `571dc53583` 2026-12-20 19:49 [gpu] Simple lighting for cards without ray tracing (LARP_SCREEN_PROBES_LIGHT=simple)  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/simple.rs, crates/larp-gpu/src/screenprobes_simple.hlsl)_
- `5fa1060458` 2026-12-20 19:49 [core] Intel XeSS upscaling on any card, with its launcher choices  _(files: apps/larp-launcher/src/deps.rs, apps/larp-launcher/src/interior.rs, apps/larp-launcher/src/play.rs, apps/larp-launcher/src/texts.rs …)_
- `baa5c07429` 2026-12-20 19:49 [gpu] Frame generation fixes: DLSS 3x and 4x, XeSS FG errors, panel line  _(files: apps/larp-launcher/src/play.rs, apps/larp-launcher/src/ui.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/overlay/perf.rs …)_
- `a4895b0a49` 2026-12-20 19:49 [core] Frame generation from motion vectors (2x to 4x) on any card  _(files: crates/larp-game/src/settings.rs, crates/larp-gpu/src/dlssfg.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/mvfg.hlsl …)_
- `9eb29dbf9d` 2026-12-20 19:37 [gpu] Mesh records: commands recorded straight to the host list send the gathered mesh draws first  _(files: crates/larp-gpu/src/list.rs)_
- `bfc8436e59` 2026-12-20 19:02 [shader] Translation manifest for the new sources (the phone program's rules changed; signatures unchanged)  _(files: crates/larp-shader/translation-manifest.txt)_
- `5890322336` 2026-12-20 18:42 [gpu] Light store on by default wherever the lighting set runs (LARP_PROBE_WORLD_CACHE: 0 or off leaves it out); docs and changelog  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/worldcache.rs, crates/larp-gpu/src/screenprobes_cache.hlsli, crates/larp-gpu/src/screenprobes_cache_trace.hlsli)_
- `f0bb3662be` 2026-12-20 18:42 [shader] Phone screen: the gain rule on its program is removed (LARP_PHONE_SCREEN); the light store gives the phone its brightness  _(files: crates/larp-shader/src/emit/by_hash.rs)_
- `4cdbc70f63` 2026-12-20 18:37 [gpu] Light store: the adaptive emitters' W every frame, from the room round them  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/worldcache.rs, crates/larp-gpu/src/screenprobes_cache.hlsli)_
- `c87a40afd2` 2026-12-20 18:37 [gpu] Light store: the adaptive emitters' W from the store; room corrections  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/score.rs, crates/larp-gpu/src/screenprobes/worldcache.rs …)_
- `67d86b6462` 2026-12-20 18:37 [gpu] Screen probes: the world cache's store written into the probes CS_LightMixer_SampleIrradianceCache samples, before it (its records feed the record-for  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/score.rs, crates/larp-gpu/src/screenprobes/terms.rs …)_
- `bca360ced3` 2026-12-20 18:37 [gpu] Screen probes: one light store for the world cache and the probes (with LARP_PROBE_WORLD_CACHE=1): what our probes give a cache cell is kept at the ce  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/worldcache.rs, crates/larp-gpu/src/screenprobes_cache.hlsli, crates/larp-gpu/src/screenprobes_cache_trace.hlsli)_
- `e4d5f59054` 2026-12-20 18:37 [gpu] Light score in the log (LARP_LIGHT_SCORE=1, off when not set): once a second the luminance medians of the lit scene and the final gather's diffuse lig  _(files: crates/larp-gpu/src/dlss.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/fsr.rs, crates/larp-gpu/src/screenprobes.rs …)_
- `07b27a9926` 2026-12-20 18:37 [gpu] Screen probes: the title's world light cache fed from our probes; our probes mark its cells before its activation and, after our trace, its probes tak  _(files: crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes/worldcache.rs, crates/larp-gpu/src/screenprobes_cache.hlsli)_
- `ec53b0d21f` 2026-12-20 18:37 [gpu] Diagnostics: LARP_DUMP_DRAW_BYTES reads a dispatch's views from the compute roots (direct dispatches too, not only an indirect one's arguments)  _(files: crates/larp-gpu/src/draw.rs)_
- `45f73a8264` 2026-12-20 17:54 [gpu] Immediate samplers: a comparison replaces the filter's reduction type instead of OR-ing 0x80 into it (a minimum sampler became a maximum one); transla  _(files: crates/larp-gpu/src/shader_replace.rs, crates/larp-shader/src/emit/mod.rs, crates/larp-shader/src/emit/sampler.rs)_
- `de37d6e717` 2026-12-20 17:54 [gpu] Indirect dispatches: the trail map blit and the two indirect in-scattering diffusion passes run in parts (their records can pass 65,535 groups in x);   _(files: crates/larp-gpu/src/indirect.rs)_
- `52cead1f26` 2026-12-20 10:30 [gpu] Screen probes: a mirror ray that has crossed an opening makes no more frame searches, still looking for the hit that undoes it; the exits are the same  _(files: crates/larp-gpu/src/screenprobes.hlsl, crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes_sky.rs)_
- `aecea71d8c` 2026-12-20 10:28 [gpu] Openings covered at their own plane give no light by default  _(files: crates/larp-gpu/src/screenprobes_sky.hlsli, crates/larp-gpu/src/screenprobes_sky.rs)_
- `5eb6f91502` 2026-12-20 09:36 [gpu] Openings covered at their own plane give no light: with LARP_PROBE_OPENING_PLANE=1 (off) an opening whose face the occupancy grid shows solid just ins  _(files: crates/larp-gpu/src/screenprobes.rs, crates/larp-gpu/src/screenprobes_sky.hlsli, crates/larp-gpu/src/screenprobes_sky.rs)_
- `3c9569e5f8` 2026-12-20 08:43 [shader] Translation manifest for the new sources (no output changed)  _(files: crates/larp-shader/translation-manifest.txt)_
- `021fb4cdf8` 2026-12-20 08:43 [gpu] Branches on a negated condition branch on the condition on AMD (LARP_AMD_BRANCHES=1, off)  _(files: crates/larp-gpu/src/shader_cache.rs, crates/larp-shader/src/emit/bitcode.rs, crates/larp-shader/src/emit/bitcode/opt.rs, crates/larp-shader/src/emit/key.rs …)_
- `1797568181` 2026-12-20 08:22 [gpu] Audio threads beside the raised recording threads: with LARP_AUDIO_WITH_RECORDERS=1, where LARP_FRAME_THREADS=record raises recording threads to highe  _(files: crates/larp-gpu/src/threadpol.rs)_
- `20aec31c5c` 2026-12-20 08:17 [gpu] Streamed memory: with LARP_STREAM_REFUSAL_WAIT=1 a thread refused more than 64 times in a row, with nothing given back between, waits after each until  _(files: crates/larp-gpu/src/pager.rs)_
- `9e9539e762` 2026-12-20 08:15 [gpu] Stream budget by the card's memory: --stream-budget auto (what play-rx5700xt.cmd passes when LARP_STREAM_BUDGET is not set) takes 3000 MB on a card of  _(files: apps/larp/src/main.rs, apps/larp/src/run.rs, crates/larp-gpu/src/pager.rs)_
- `af70aa8fee` 2026-12-20 07:54 [gpu] Written-down command lists start at 16 processors  _(files: crates/larp-gpu/src/thin.rs)_
- `d73cc99613` 2026-12-20 07:33 [gpu] Card memory the CPU maps is taken by default where the host has it  _(files: crates/larp-gpu/src/caps.rs, crates/larp-gpu/src/perf_flags.rs)_
- `fbdad44f31` 2026-12-20 03:36 [shader] Translation manifest for the new sources (no output changed)  _(files: crates/larp-shader/translation-manifest.txt)_
- `6f42c116da` 2026-12-20 03:36 [gpu] Check tool: the profile decides mesh records, no host device is made  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/shader_manifest.rs)_
- `0bc6c0b09c` 2026-12-20 03:36 [shader] Translator log: sites lowered as misses say so on hosts without ray queries  _(files: crates/larp-shader/src/emit/sites.rs)_
- `68e0568cee` 2026-12-20 03:36 [gpu] Shader cache: the writer drains when the pipeline hold ends and at exit  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/make.rs, crates/larp-gpu/src/shader_cache.rs, crates/larp-pipeline/src/cache.rs)_
- `173ad73b05` 2026-12-20 03:36 [shader] Translation manifest for the RX 9000 and RX 5000 profiles  _(files: crates/larp-shader/translation-manifest.txt)_
- `84ab750e8b` 2026-12-20 03:36 [gpu] Check tool: LARP_CHECK_THREADS translates on fewer threads where memory is short  _(files: crates/larp-gpu/src/shader_manifest.rs)_
- `6918066d18` 2026-12-20 03:36 [gpu] Shader cache: one form dispatch, entries with their facts, writes off the path  _(files: crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/host.rs, crates/larp-gpu/src/pipeline/make.rs, crates/larp-gpu/src/shader_cache.rs …)_
- `f7c2335079` 2026-12-20 03:36 [other] Pipeline cache: entries given at once, written by a bounded writer  _(files: crates/larp-pipeline/src/cache.rs)_
- `84e510ba6c` 2026-12-20 03:03 [gpu] LARP_RT_PHASE defaults to auto: the ray-tracing scene pass of render phase 78 is left out exactly when the host builds no ray-tracing structures, deci  _(files: apps/larp/src/hooks.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/scenepass.rs)_
- `cbbac36f53` 2026-12-20 03:03 [core] Ray-tracing scene pass of render phase 78 left out when the host builds no ray-tracing structures, behind LARP_RT_PHASE=auto|skip (default run): its s  _(files: apps/larp/src/hooks.rs, apps/larp/src/run.rs, crates/larp-game/src/hooks.rs, crates/larp-gpu/src/host.rs …)_
- `b15a6b3390` 2026-12-19 13:56 [gpu] Our shaders: kept across runs and built at the menu  _(files: crates/larp-gpu/src/ambient.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/lib.rs, crates/larp-gpu/src/ours.rs …)_

## apxllxz/Aetos — 17 new code commit(s) (compare)

- `615c4b1d08` 2026-12-19 22:54 [other] perf: enable DOM_LOADS and EXTRA in the validated launcher  _(files: tools/dist/bin/launch.ps1)_
- `9d496e02ba` 2026-12-19 23:15 [gpu] perf(gpu): cache barrier resource resolution within each call  _(files: crates/larp-gpu/src/barriers.rs)_
- `4e771ee1a9` 2026-12-19 23:20 [gpu] perf(gpu): reuse host texture and copy identity within barrier calls  _(files: crates/larp-gpu/src/barriers.rs)_
- `f19a016d51` 2026-12-20 14:17 [gpu] Revert "perf(gpu): reuse host texture and copy identity within barrier calls"  _(files: crates/larp-gpu/src/barriers.rs)_
- `c5ab38912b` 2026-12-20 14:17 [gpu] Revert "perf(gpu): cache barrier resource resolution within each call"  _(files: crates/larp-gpu/src/barriers.rs)_
- `18d893a78a` 2026-12-20 14:26 [other] fix(launcher): restore Unicode UI and roll back regressed barrier caches  _(files: tools/dist/launcher.cmd, tools/launcher.ps1, tools/package-release.ps1)_
- `bf8b93102a` 2026-12-20 16:59 [gpu] fix(version): embed 1.9.10 consistently and guard release packaging  _(files: apps/larp/build.rs, crates/larp-gpu/build.rs, tools/package-release.ps1)_
- `9d08abf035` 2026-12-20 17:23 [gpu] fix(xefg): smooth late-batch pacing and avoid VRAM spill stalls  _(files: crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/xefg/pacer.rs, tools/dist/launcher.cmd, tools/launcher.ps1)_
- `ef35b97a7e` 2026-12-20 17:41 [other] tools: add reproducible XeSS FG pacer log analyzer  _(files: tools/analyze-xefg-log.py)_
- `3490300f37` 2026-12-20 17:45 [other] tools: report steady-state XeSS FG pacing separately  _(files: tools/analyze-xefg-log.py)_
- `ba5051b5c1` 2026-12-21 02:05 [core] release: Aetos 1.9.12 — fix VRAM telemetry deadlock, fix hardware async compute, and port PengVIn perf wins  _(files: apps/larp/src/hooks.rs, apps/larp/src/main.rs, apps/larp/src/native_jobs.rs, apps/larp/src/run.rs …)_
- `5ebcc69cd3` 2026-12-21 02:28 [gpu] Aetos 1.9.13: promote 94 pr1029 HLSL replacements + dual-variant RDNA 2 Wave64 engine  _(files: apps/larp/build.rs, crates/larp-gpu/src/shader_replace.rs, shaders/replace/002e93a6cc2aa355.compute.hlsl, shaders/replace/02737aba304c298a.compute.hlsl …)_
- `bc1d03c38b` 2026-12-21 03:10 [core] Aetos 1.9.14: fix remap_mesh_sig_ids worker panic and GateStore detour length  _(files: crates/larp-game/src/hooks.rs, crates/larp-shader/src/emit/bitcode.rs, tools/dist/launcher.cmd, tools/launcher.ps1)_
- `1de9fcf9d5` 2026-12-21 03:26 [gpu] Aetos 1.9.15: sanitize rt/host/draw commands for D3D12_COMMAND_LIST_TYPE_COMPUTE  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/draw.rs, crates/larp-gpu/src/host.rs, crates/larp-gpu/src/rt.rs …)_
- `b0ab9d38d6` 2026-12-21 03:47 [gpu] Aetos 1.9.16: restore 1.9.11 visual fidelity, narrow barriers, and async_compute=off defaults  _(files: crates/larp-gpu/src/barriers.rs, crates/larp-gpu/src/pipeline.rs, crates/larp-gpu/src/pipeline/host.rs, crates/larp-shader/src/emit/bitcode.rs …)_
- `d901ba1b3c` 2026-12-21 04:16 [gpu] release: Aetos 1.9.17 — fix VRAM overflow 10 FPS stall (kept-mip ceiling, proactive guard, D3D12MA >4 MiB committed, heap spare release)  _(files: crates/larp-gpu/d3d12ma/shim.cpp, crates/larp-gpu/src/cardmem.rs, crates/larp-gpu/src/heaps.rs, crates/larp-gpu/src/mips.rs …)_
- `619f7d7bc8` 2026-12-21 04:48 [core] release: Aetos 1.9.18 — remove PengVIn leftovers, revert shim.cpp 4 MiB tweak, port Vodka 0.8 + #3431 perf wins  _(files: apps/larp/build.rs, apps/larp/src/hooks.rs, apps/larp/src/main.rs, apps/larp/src/native_jobs.rs …)_

## Latest heads

| Repo | Head |
|---|---|
| skuza-oss/vodka | `da4549a766` |
| VGLALALA/vodka-rdna | `d1d41b3c47` |
| recompdev/tequila | `b24b3df802` |
| larp-more-better/larp-more-better | `82a3657af3` |
| JaxeMaster/Jaxe | `f5d13d7d46` |
| VictoryX-dev/Revive | `6372f99a46` |
| sanzaru-js/BedLarp | `2b2bba8e23` |
| gabztoo/LumeGX-RDNA1 | `934227196e` |
| wizard369op/wizardslop | `5ec975fd09` |
| LadrilloEnBici/Allan | `b31fca6d32` |
| fabionfsc/sixseven | `14785f5e8f` |
| WERFESR/PANDIK-WERFESR-SHADDER | `5632898ff3` |
| apxllxz/Aetos | `619f7d7bc8` |

