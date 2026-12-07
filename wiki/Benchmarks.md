# Benchmarks

Measurements are planned from version `0.0.1`. The first benchmark compares the same Vulkan vector-add operation through Rust and Ruby. Subsequent versions add reductions, matrix multiplication, Autograd, Transformer inference and end-to-end training.

Release reports will record GPU and driver, operating system, commit, dtype, shapes, repetitions, warm-up, median and p95. Kernel, transfer and end-to-end times are measured separately. Reports also include throughput, memory use and, for training workloads, time to reach a specified loss.

PyTorch `v2.9.0` is the reference for correctness and matched comparison cases. Compare performance on matching workloads and report the device and backend alongside each result. Software Vulkan tests validate the benchmark harness, while physical GPU measurements supply the release baseline.
