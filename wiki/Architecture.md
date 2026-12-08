# Architecture

The planned execution path is Ruby script → native Ruby extension written in Rust → shared Rust tensor engine → Vulkan Compute → physical GPU. Rust applications call the same tensor engine through its public API.

The engine will select a Vulkan compute queue, allocate GPU buffers, dispatch SPIR-V compute shaders and synchronize dependent operations. Tensors remain on the device until the caller requests a host readback. The first release targets one-dimensional `f32` tensors and elementwise addition. Both interfaces will expose detectable device errors when a compatible GPU is unavailable.

Starting in `0.2.0`, Autograd will track operations for reverse-mode differentiation. The 1.0 release targets first-order gradients, Transformer inference and training, and versioned checkpoints through both the Rust and Ruby APIs. The required training path runs forward, backward and optimizer updates on Vulkan.

Models move in and out through Safetensors (from `0.4.0`, also the checkpoint container), ONNX import (`0.5.0`) and export (`0.7.0`), and GGUF with `Q8_0`, `Q4_0` and `Q4_1` block quantization (`0.6.0`). The parsers are written in Rust and treat every model file as untrusted input.

Unit tests and Cucumber scenarios cover the shared behavior. Software Vulkan can exercise integration on hosted CI. Release verification includes runs on physical GPUs.
