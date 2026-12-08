Feature: Tensor operations on a Vulkan device
  Ruby scripts create f32 tensors on a Vulkan device, add them with a compute
  shader and read the result back to Ruby arrays.

  @v0_0_1 @physical_gpu
  Scenario: Add two tensors from a Ruby script
    Given a physical Vulkan compute device
    And two f32 tensors [1.0, 2.0] and [3.0, 4.0] resident on that device
    When the Ruby script adds the tensors and reads the result
    Then it receives [4.0, 6.0]
    And the trace records a Vulkan compute dispatch on that physical device

  @v0_0_1
  Scenario: Add two tensors on the configured Vulkan device
    Given the Vulkan device selected by NEURALRUBY_VULKAN_MODE
    And two f32 tensors [1.0, 2.0] and [3.0, 4.0] resident on that device
    When the Ruby script adds the tensors and reads the result
    Then it receives [4.0, 6.0]
    And the trace records a Vulkan compute dispatch on that device

  @v0_0_1
  Scenario: Reject tensors of different lengths
    Given the Vulkan device selected by NEURALRUBY_VULKAN_MODE
    And two f32 tensors [1.0, 2.0] and [3.0] resident on that device
    When the Ruby script adds the tensors and reads the result
    Then it receives NeuralRuby::ShapeError

  @v0_0_1
  Scenario: Reject a device request in an environment without a physical GPU
    Given a test process whose Vulkan adapter discovery exposes no physical compute device
    When a Ruby script requests a Vulkan device
    Then it receives NeuralRuby::DeviceError
