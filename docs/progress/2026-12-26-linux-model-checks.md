# Linux model checks

The download panel uses the same memory check as the installer. For example, 14.75 GiB falls below the 15 GiB Linux minimum even though it rounds to 15. RePixel only saves confirmation of an unknown graphics memory size when the selected model meets the other requirements.

An Apple M1 running Linux passed the small GPU tests through OpenGL. With the full 8-bit Fine detail model, the driver refused a 256 MiB allocation while encoding the tile. It allows 128 MiB per storage buffer. RePixel now checks the largest layer before downloading or running a large model. The limit applies to a single buffer even when the system has enough total memory.

Fine detail now defaults to low memory mode on integrated Linux GPUs. Automatic retry remains available with `REPIXEL_FINE_DETAIL_MEMORY=auto`. GPU upload and readback errors reach the caller. The loader reuses the file sizes, configuration and weight format it already read.

See [Linux hardware checks](../hardware-support.md#linux-hardware-checks) for the full-model test.

## Direct M1 tests

The runner test bypassed the app’s eligibility check to exercise the failure path. It used the verified 8-bit weights and a 256 × 256 input at 4×. Each process ran under a 9 GiB memory limit. The figures below measure time to failure and peak memory charged to the test’s control group, including file cache. They do not measure upscaling speed or GPU memory alone.

| Mode | Time to error | Peak memory |
|---|---:|---:|
| Low | 68 s | 6.9 GiB |
| Auto | 121 s | 9.0 GiB |
| Unified | 79 s | 6.6 GiB |

All three returned a GPU allocation error before producing an image. Automatic retry cannot overcome a fixed buffer limit. The installed Vulkan driver did not report conformance. A separate experimental run reached Vulkan but ran out of memory, so RePixel keeps wgpu’s normal driver checks.
