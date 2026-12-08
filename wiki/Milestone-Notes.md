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

- **Deferred.** The `@physical_gpu` scenario and the full benchmark on a physical GPU need a `bundle exec rake physical_validation` run on a machine with a physical Vulkan GPU. Add the physical results, with GPU, driver and commit, here before tagging `v0.0.1`.

For each milestone, add an English entry to this page through a pull request. Record completed behavior, API or compatibility changes, test results and links to the GitHub milestone, benchmark reports and release when available. Clearly identify deferred work. Merge the notes before closing the milestone when possible. A later correction merged into `main` also republishes the page.

The [closed milestone index](https://github.com/InzLukaszFuszara/NeuralRuby/wiki/Milestones) is generated from GitHub milestone state. It records closure independently of these editorial notes.
