# Milestone Notes

## 0.0.1 (in progress)

- **Completed behavior.** `Device::vulkan` / `NeuralRuby::Device.vulkan` select a Vulkan 1.2 device by index under the `physical` or `software` policy. One-dimensional `f32` tensors are uploaded through staging buffers, added by a SPIR-V compute shader with a grid-stride loop and read back with `to_vec` / `to_a`. Devices report their properties and a dispatch and transfer trace.
- **Errors.** Missing drivers, empty discovery and invalid indices raise `NeuralRuby::DeviceError`. Empty tensors and mismatched lengths raise `NeuralRuby::ShapeError`.
- **Tests.** Rust unit and integration tests, Minitest and Cucumber pass on Mesa Lavapipe. The `@physical_gpu` scenario and the full benchmark still need a run of the `Physical Vulkan validation` workflow.
- **Benchmark.** `cargo bench -p neuralruby --bench vulkan` measures upload, dispatch, GPU kernel time (Vulkan timestamps), readback and end-to-end time for 1 024, 65 536 and 1 048 576 elements through Rust and Ruby, and reports median, p95 and elements/s.
- **Deferred.** Physical GPU results and the release benchmark report.

For each milestone, add an English entry to this page through a pull request. Record completed behavior, API or compatibility changes, test results and links to the GitHub milestone, benchmark reports and release when available. Clearly identify deferred work. Merge the notes before closing the milestone when possible. A later correction merged into `main` also republishes the page.

The [closed milestone index](https://github.com/InzLukaszFuszara/NeuralRuby/wiki/Milestones) is generated from GitHub milestone state. It records closure independently of these editorial notes.
