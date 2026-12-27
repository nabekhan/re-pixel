# Reported memory on Windows and Linux

Windows checks and displays the same 15 GiB minimum for Fine detail, dust removal and Colorize. The download panel shows reported RAM to two decimal places and rounds down so a shortfall stays visible. The eligibility threshold is unchanged.

On AMD, RePixel checks every matching graphics client before adding reusable VRAM to free VRAM. Missing or malformed readings leave the total unknown. A driver reporting zero still allows RePixel to enforce the free-memory check.
