# Fine detail on Linux with shared GPU memory

This change adapts [PR 10](https://github.com/juansebsol/re-pixel/pull/10) at `8bc3926` and [PR 11](https://github.com/juansebsol/re-pixel/pull/11) at `7197ad1` to the current low-memory runner.

- Dedicated Linux cards get a fresh VRAM check before the first tile. The threshold follows the current 4 GB card requirement. Shared GPUs use system memory.
- Linux uses matrix products for stride-one convolutions and FP16 for supported transformer operations. The strip loop keeps the row overlap for each convolution. Linux estimates still come from local runs.
- On shared Linux GPUs the runner reads one packed transformer block per upload from an open file. This frees the space the other 49 blocks would occupy. The cost is reading the weights again on each tile.
- [Apple Vulkan testing](../hardware-support.md#experimental-vulkan-on-apple-silicon) is opt-in. Default adapter selection stays in place.

## M1 measurements

One 256 × 256 test scene at 4×, strength 4, using the pinned 8-bit weights. The 16 GB M1 ran the Vulkan probes under a 9 GiB memory limit with up to 2 GiB of swap. Peak memory includes the control group's file cache. The quality check covers the 256 × 256 reference crop published with the tests.

| Probe | Time | Peak | PSNR |
|---|---:|---:|---:|
| Load the transformer after encoding, original kernels | 937 s | 8.16 GiB | 42.82 dB |
| PR 11 kernels with larger strips, load after encoding | GPU allocation failed after the transformer | 8.69 GiB | No image |
| Stream blocks, 32 MiB FP32 strips | 375 s | 6.21 GiB | 48.07 dB |
| Normal model loader with streaming, separate run | 296 s | 7.53 GiB | 48.05 dB |

The last run used the repository's `the_installed_runner_matches_the_publisher_on_a_real_tile` test with the GPU and models required. It measured 0.78 s to load and 295.55 s for the tile. The test took 299.36 s overall. Sampled process RSS peaked at 5.16 GiB. The control group used up to 8.1 MiB of swap.

These are single debug runs. The machine was also compiling during parts of the later tests. Neither desktop latency nor the effect of any one optimization was measured separately.
