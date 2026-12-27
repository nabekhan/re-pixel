# Linux GPU memory checks for Klein and AMD

Dust removal and Colorize check the largest buffer used by either the transformer or the decoder before installation and execution. For a 768-pixel tile, the transformer combines 4,608 image tokens with 512 instruction tokens. Each produces 18,432 FP32 values, or 360 MiB for the whole matrix.

On AMD, RePixel reads `drm-resident-vram` and falls back to `drm-memory-vram` on older drivers. Each client counts once even when the driver reports both fields.
