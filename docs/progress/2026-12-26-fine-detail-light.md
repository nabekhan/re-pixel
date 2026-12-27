# 2026-12-26 — A light version of Fine detail for PCs with less memory

Fine detail needed 16 GB of memory in a PC. Kandinsky Lab published a smaller version of its model on 2026-12-18, Kandinsky ImageSR
2.0 Flash (MIT). The owner chose to offer it beside the full one after comparing their results.

## What changed

- **One "Fine detail" in the list, two versions behind it.** Its download window now offers Full and Light.
  - With 16 GB of memory or more, Full is chosen and marked as recommended. Light can be chosen instead.
  - On a PC with less, Light is chosen and recommended. Full stays in view, greyed out, with the reason.
  - Where a computer can run either, "Change Version…" under the strength opens the same window later. A version already installed
    is used at once.
- **Light:** 4.2 GB fetched instead of 8.1 GB, 2.2 GB kept instead of 4.2 GB, and a PC with 8 GB of memory instead of 16 GB. The
  graphics card needs 4 GB of its own in both. A Mac needs 16 GB in both.
- **Commands:** `models.set_fine_detail_version`, `models.download` with `fine_detail_light`, and in the command line
  `models download fine-detail-light` and `upscale --fine-detail-version full|light`.
- **The runner** (`repixel-upscale-diffusion`) runs both versions on both of its engines. What differs in the network is in
  [design/kandinsky-imagesr.md](../design/kandinsky-imagesr.md#the-light-version).
- **People who have Fine detail keep the full version**, with nothing to do.

## Checked

- Against the publisher's own code, four reference tiles: 50.7–52.5 dB on Candle, 49.5–52.1 dB on Burn (the tests' bar is 42 dB).
- Installed from the publisher's files on an Apple M5 Pro, converted, and run. Peak memory there: 6.9 GB, 8.9 GB for the full version.
- The window with 64 GB, with a pretended 8 GB PC, with both versions installed, and at the smallest window size.

## Where it is weaker, and its New detail

At 4×, small faces and small text come out a little weaker than with the full version. **A very blurry photo stays soft at New detail
4**, where the full version repairs it. The publisher's own code gives the same results.

New detail therefore starts at 6 for the light version, and stays at 4 for the full one (the owner's decision, after trying both). Three
very blurry pictures were repaired at 6. Six normal ones came out nearly the same at 4 and at 6, but for one more wrong letter in a
page of text. At 1× and 2× the photos tried are good at either level, and text is a little worse at 6. A level that someone chooses
holds for both versions.

## Not verified

- **No Windows PC has run the light version**, and no PC with 8 GB of memory. The 8 GB is worked out from what the full version held on
  an RTX 3070 PC ([hardware support](../hardware-support.md#fine-details-light-version-2026-12-26)).
- Its speed on an M4 and on an RTX 3070. The window gives the full version's figures and says so.
