# Fine detail throughput on a 16 GB M1 running Linux

The experimental Apple Vulkan path took 162.4 seconds for the first 4× tile through the installed-model loader. Loading took another 0.23 seconds. The publisher's crop scored 48.06 dB. The [hardware guide](../hardware-support.md#experimental-vulkan-on-apple-silicon) explains how to opt in.

We have no matching macOS timing for this M1. The [macOS numbers](../design/fine-detail-on-burn.md) came from an M4. They cannot establish parity on an M1.

## What changed

- The Linux VAE uses overlapping views to form the input to one matrix product per strip. Apple Vulkan also uses this for stride-2 downsampling. The 36 MiB FP32 budget splits common 3×3 layers into equal strips. A short final strip can require a separate kernel benchmark.
- The transformer reserves the space Burn needs for Q8 scales before filling the buffer. This avoids reallocating the weights and copying them again to shrink the allocation.
- On Apple Vulkan the transformer expands the current Q8 matrix to FP16 where supported. It dispatches a block before preparing the next. The first upload stays ahead of embedding. The encoder, normalization and residuals keep their precision.
- When Apple Vulkan initializes CubeCL first, it reduces the default adaptive benchmark from 3–10 samples to 1–2. This trades some precision in kernel selection for less startup time. Earlier initialization or a custom sample budget can leave the original behavior in place.

## Trials

These runs used the Apple M1 (G13G B1), Vulkan, RePixel’s Q8 conversion of the published weights and the repository's reference scene. Each row started a new process. The first tile used 4×, the next 2×, both at strength 4 with 1024 × 1024 output. Compare the same column across rows. A temporary build timed the stages and saved RGB output. Rust 1.100.0 used release optimization with LTO off and 16 codegen units in both builds.

| Trial | First tile | Second tile | First crop PSNR | Second crop PSNR |
|---|---:|---:|---:|---:|
| Before this pass, including the earlier memory changes | 227.1 s | 109.5 s | 48.05 dB | 46.09 dB |
| Patch views and downsampling, 144 MiB FP32 strips | 219.3 s | 99.6 s | 48.03 dB | 46.07 dB |
| Same, 36 MiB strips | 188.7 s | 101.3 s | 48.07 dB | 46.05 dB |
| Also reduce CubeCL timing samples | 159.6 s | 100.1 s | 48.06 dB | 46.09 dB |
| Also reserve Q8 scale space and expand each matrix | 163.8 s | 99.5 s | 48.10 dB | 46.08 dB |
| Also overlap the next block | 159.3 s | 96.1 s | 48.07 dB | 46.07 dB |

The last trial reduced elapsed time by 30% and 12% respectively. The first tile spent 40.0 seconds encoding, 82.2 in the transformer and 37.1 decoding. The second spent 13.5, 63.7 and 19.0 seconds. Single runs cannot resolve small differences reliably. On the two full tiles the 99th percentile absolute change from the starting build was one level per 8-bit channel. The largest changes were two and four levels. Outputs differed slightly between runs.

The last trial peaked at 4.53 GiB sampled process RSS and 5.56 GiB charged to the control group, including cache. The starting build measured 4.56 GiB and 6.73 GiB. Both had a 9 GiB memory limit and a 2 GiB swap limit. Sampling once per second can miss brief peaks. File cache and other applications affect both runs.

In the separate installed-loader test the group used no swap. A small GTK surface measured Wayland frame callbacks. The 99th percentile interval was 16.77 ms with one 136 ms gap at startup. Input latency was not measured.

## Verification without timing probes

The release test loaded the real model once and ran all four reference cases in one process. With the compiler idle, the optimized builds processed 19–21% more tiles per minute. The runs used the same settings as the trials above. The CPU and GPU share memory, so the control group includes file cache and GPU allocations. Its peak and swap varied too much to claim a consistent reduction.

| Run order | Four tiles | Sampled peak RSS | Group peak | Peak swap |
|---|---:|---:|---:|---:|
| Optimized | 450.91 s | 4.54 GiB | 7.55 GiB | 112 MiB |
| Before this pass | 544.98 s | 4.54 GiB | 4.92 GiB | 64 MiB |
| Optimized, final build | 456.23 s | 4.34 GiB | 4.64 GiB | 24 MiB |

The following times are from the final build. The first image includes kernel tuning. Each output was 1024 × 1024.

| Scale | Strength | Tile time | Publisher crop PSNR |
|---|---:|---:|---:|
| 4× | 4 | 159.6 s | 48.03 dB |
| 2× | 4 | 96.4 s | 46.09 dB |
| 1× | 4 | 96.6 s | 45.69 dB |
| 4× | 8 | 100.9 s | 45.68 dB |

The 99th percentile frame interval was 16.74 ms on the final build and 16.75 ms on the starting build. An earlier run during a three-job workspace build took 1,482 seconds and passed all four comparisons. Those runs cannot separate contention, thermal limits and kernel selection. Benchmark with the compiler idle.

## Other choices

Two, five and eight attention heads per batch gave no consistent advantage over four. Omitting the explicit attention scale slowed individual blocks from about 1.2 seconds to 6.8–8.6. The M1 keeps four heads and the explicit scale. CubeCL persistence stays off because it pulls in an embedded database and a sync client.

The full dust test exposed a separate problem in CubeCL's Q4 tuning. Some candidates read four values from a word containing eight. They panicked inside the tuner and GPU work continued very slowly. The run was stopped. Expanding one matrix at a time on Apple Vulkan completed the dust reference in 420 seconds with FP32 products (55.47 dB). FP16 products took 296 seconds (55.95 dB). Both cleared the 45 dB threshold. The M1 now uses FP16 for these products where supported. Devices without FP16 keep FP32. The dust and colorization transformer also checks memory pressure between blocks.

## Review and checks

The review found two gaps in the dust path. The Q4 test read back the unpacked values but never multiplied them, and the transformer did not check Linux memory pressure between blocks. The test now compares the product with two CPU dot products on the selected device. The transformer checks pressure after each synchronized block, as Fine detail does.

- `RUST_TEST_THREADS=1 CARGO_BUILD_JOBS=3 cargo xtask ci` passed all six checks on the normal Linux path. Cargo reported 340 passing tests. Tests with optional hardware or files can return early.
- The optimized diffusion binaries ran serially with `REPIXEL_APPLE_VULKAN=1`, `REPIXEL_GPU_REQUIRED=1`, `REPIXEL_MODELS_REQUIRED=1` and both sets of verified model files. All 12 unit tests and 18 integration tests reported success. The Mac-only Candle comparison returned early. The dust crop scored 55.69 dB. Fine detail scored 45.58–48.07 dB and took 102–103 seconds per warm tile after the other tests.
- The final integration run lasted 845 seconds. Wayland frame callbacks had a 16.72 ms 99th percentile and a 20.39 ms maximum. There were no GPU worker panics. This run exercised the headless runners. It did not measure desktop input latency or verify other GPUs.
