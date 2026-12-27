# Reject oversized model dimensions

The converter and both Fine detail backends check the packed row size before using it. Configuration loading also checks the sum of the rotary axis widths. The hostile-input test sets oversized dimensions on a temporary synthetic model and checks that loading returns a model error.
