# 2026-12-26 — Large photos at a size that is allowed

[GitHub issue #43](https://github.com/juansebsol/re-pixel/issues/43): a 24,000 × 5,398 picture at 2× with General or
Art failed with "an image edge may be at most 65535 pixels (got 96000 x 21592)", after every tile had run. The size
asked for, 48,000 × 10,796, is allowed.

**Cause:** a 4× model makes a 4× picture first, which is then resampled to the size asked for. The limits for a source
and a result (65,535 pixels an edge, 1 gigapixel) were applied to that picture in between as well, and only at the end.
With a 4× model it affected every source over 16,383 pixels an edge or 62.5 megapixels.

## Changed

- A pass that makes more than the limits allow runs in strips: each row of finished tiles is resampled to the size it
  goes to and dropped, so the picture in between is never held whole. The tiles, their joins and the filter's sums are
  the same as before, and so is the detail.
- A pass within the limits runs as before, and gives the same pixels.
- A run in strips that needs more memory than the computer has is refused before any model runs, dust removal,
  colorizing and compression repair included. The message names the size asked for.
- A factor that asks for too large a size is refused with that size. It said 65536 for any of them.
- When a run changes the shape so much that the picture between two passes would be over the limits, its long edge is
  brought to the target's first.

## Measured

A 24,000 × 5,398 photo at 2×, General, on an Apple M5 Pro with 64 GB (a sharp photo, mirrored to that size):

| | Time | Peak memory |
|---|---|---|
| In strips, full detail (`--detail full`) | 154 s | 7.6 GB |
| Shrunk to half first (`--detail 2`), then 4× | 45 s | 6.7 GB |

- A part of the result in strips is byte for byte what the same part gives when enlarged on its own.
- Shrinking first is faster but loses detail. On a 1,200 × 750 part of a photo whose larger original is known, General
  scored 33.97 dB at full detail and 30.74 dB shrunk first; Art 36.40 and 32.39, Web photo 34.11 and 30.43.
- Pictures within the limits: General, Art and Web photo give the same bytes as before the change.

Dust removal, colorizing, compression repair and face restoration work at the source's size or on one face at a time,
so none of them reaches the limits this way.

## Tests

- Wide, tall and reshaped pictures over the limit, and one that takes two passes, give exactly the picture a run held
  whole gives, for tiles side by side, blended and in windows. The estimate counts the same tiles.
- A size the computer has no memory for starts no tile, and is refused before colorizing.
- The engine enlarges a 17,000-pixel-wide picture at 2× with a 4× model.

## Limits

- With real detail on Auto (the default), a picture is judged by its middle 1,024 × 1,024 pixels, whatever its size. The
  photo above is hazy there and sharp elsewhere, so Auto shrinks it first; `--detail full` keeps its detail. This was so
  before, and is not changed here.

## Not verified

- Photo, Text and Fine detail with the real models over the limit; their ways of tiling are covered by stand-ins.
- Windows and Linux.
