# Milestone Notes

## 0.0.1 (in progress)

Issues: [#3](https://github.com/InzLukaszFuszara/NeuralRuby/issues/3) (closed), [#4](https://github.com/InzLukaszFuszara/NeuralRuby/issues/4), [#5](https://github.com/InzLukaszFuszara/NeuralRuby/issues/5), [#6](https://github.com/InzLukaszFuszara/NeuralRuby/issues/6). Implementation: [pull request #8](https://github.com/InzLukaszFuszara/NeuralRuby/pull/8).

- **Completed behavior.** `Device::vulkan` / `NeuralRuby::Device.vulkan` select a Vulkan 1.2 device by index under the `physical` or `software` policy. One-dimensional `f32` tensors are uploaded through staging buffers, added by a SPIR-V compute shader with a grid-stride loop and read back with `to_vec` / `to_a`, which waits for the GPU before reading. Devices report their properties and a dispatch and transfer trace.
- **Errors.** Missing drivers, empty discovery, invalid indices and tensors from different devices raise `NeuralRuby::DeviceError`. Empty tensors and mismatched lengths raise `NeuralRuby::ShapeError`.
- **Tests.** Rust unit and Vulkan integration tests, Minitest, RuboCop and Cucumber pass in GitHub CI on Mesa Lavapipe with no skipped tests. [CI run](https://github.com/InzLukaszFuszara/NeuralRuby/actions/runs/48029832398), artifact `neuralruby-software-vulkan`.
- **Benchmark.** `cargo bench -p neuralruby --bench vulkan` measures upload, dispatch, GPU kernel time (Vulkan timestamps), readback and end-to-end time for 1 024, 65 536 and 1 048 576 elements through Rust and Ruby, and reports median, p95 and elements/s.

The smoke run in the CI run above used llvmpipe (Mesa 26.2.4, LLVM 22.1.2) on a GitHub-hosted Linux x86_64 runner, with 1 warm-up run and 3 repetitions. These software-Vulkan figures check the harness and are not a performance baseline.

| API | Elements | End-to-end median | End-to-end p95 | Kernel median | Elements/s (end-to-end) |
| --- | --- | --- | --- | --- | --- |
| Rust | 1 024 | 0.403 ms | 0.423 ms | 0.073 ms | 2.54 M |
| Rust | 65 536 | 1.302 ms | 1.399 ms | 0.438 ms | 50.3 M |
| Ruby | 1 024 | 0.411 ms | 0.428 ms | n/a | 2.49 M |
| Ruby | 65 536 | 3.157 ms | 3.204 ms | n/a | 20.8 M |

- **Physical GPU validation.** `bundle exec rake physical_validation` passed at commit `4cd3bf4` on an AMD Radeon RX 5500 XT (RADV NAVI14, discrete GPU, Mesa 26.2.8, Vulkan 1.4) under Bazzite (Fedora 45 distrobox, Linux 7.3.6, Ruby 4.0.10, rustc 1.100.1). Rust tests (12 unit, 9 integration, 1 extension) and Minitest (14 runs, 40 assertions) passed with no skips, and so did the `@physical_gpu` Cucumber scenario.
- **Bug found on hardware.** RADV reports `maxComputeWorkGroupCount[0] = 4294967295`, which overflowed the tensor length limit while opening the device. The first physical run failed on it. The fix caps a dispatch at the Vulkan-guaranteed 65 535 workgroups; Lavapipe reports 65 535, so CI could not catch it.

The full benchmark on that GPU used 5 warm-up runs and 50 repetitions. Kernel time comes from Vulkan timestamps. At 1 048 576 elements the kernel moves 12 bytes per element at about 146 GB/s. End-to-end time is dominated by staging transfers.

| API | Elements | End-to-end median | End-to-end p95 | Kernel median | Elements/s (end-to-end) | Elements/s (kernel) |
| --- | --- | --- | --- | --- | --- | --- |
| Rust | 1 024 | 0.640 ms | 0.670 ms | 0.010 ms | 1.60 M | 101 M |
| Rust | 65 536 | 0.951 ms | 1.047 ms | 0.020 ms | 68.9 M | 3.36 G |
| Rust | 1 048 576 | 5.497 ms | 5.710 ms | 0.086 ms | 191 M | 12.2 G |
| Ruby | 1 024 | 0.654 ms | 0.708 ms | n/a | 1.57 M | n/a |
| Ruby | 65 536 | 2.706 ms | 2.925 ms | n/a | 24.2 M | n/a |
| Ruby | 1 048 576 | 36.117 ms | 58.390 ms | n/a | 29.0 M | n/a |

For each milestone, add an English entry to this page through a pull request. Record completed behavior, API or compatibility changes, test results and links to the GitHub milestone, benchmark reports and release when available. Clearly identify deferred work. Merge the notes before closing the milestone when possible. A later correction merged into `main` also republishes the page.

The [closed milestone index](https://github.com/InzLukaszFuszara/NeuralRuby/wiki/Milestones) is generated from GitHub milestone state. It records closure independently of these editorial notes.
