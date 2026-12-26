# Quantized models on GPUs without f16 shaders

Fine detail and the shared dust and color model widen their block scales to f32 when the GPU lacks f16 shader support. The 8-bit and 4-bit values and files stay unchanged. The estimates account for the wider scales and decoder workspace.
