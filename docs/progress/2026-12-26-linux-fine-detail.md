# Fine detail on Linux with integrated graphics

Set `REPIXEL_FINE_DETAIL_MEMORY` before launching RePixel to compare strategies.

- `auto` (default) keeps the transformer resident. If loading or drawing fails with a recognized allocation error, RePixel releases the model and retries once using block transfers and strip processing. The next tile uses the smaller configuration.
- `unified` keeps weights resident and disables the retry.
- `low` starts with block transfers and strip processing.

A lost GPU or an operating system kill cannot be recovered this way. Restart in low mode if needed. Full model performance remains unmeasured.
