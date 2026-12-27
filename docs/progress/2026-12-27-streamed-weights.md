# Streamed Fine detail weights

RePixel checks the names, shapes and number formats of packed transformer blocks before starting GPU work. It reads the blocks on demand and reports file errors separately from GPU failures.

The regression test uses the existing synthetic model. It renames a tensor in the last block, then restores the file and truncates it after loading on a shared Linux GPU.
