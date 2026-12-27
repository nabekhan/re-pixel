# AMD memory checks with incomplete process records

Fine detail leaves available VRAM unknown when the process record scan fails or an AMD client has no usable PCI address. The check still ignores records for other cards and counts explicit zero readings. This prevents a partial total from blocking a repeat job.
