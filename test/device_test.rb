# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require_relative 'test_helper'

# Tests device selection and the mapping of Rust errors to Ruby exceptions.
class DeviceTest < Minitest::Test
  include VulkanTestHelper

  def test_empty_device_discovery_raises_a_device_error
    stdout, stderr, status = run_without_vulkan_driver(<<~RUBY)
      begin
        NeuralRuby::Device.vulkan(index: 0)
      rescue NeuralRuby::Error => e
        puts e.class, e.message
      end
    RUBY

    assert status.success?, stderr
    error_class, message = stdout.lines.map(&:chomp)
    assert_equal 'NeuralRuby::DeviceError', error_class
    # Without libvulkan the loader itself is reported as unavailable.
    assert_match(/no physical Vulkan compute device was found|Vulkan is unavailable/, message)
  end

  def test_device_error_is_a_neural_ruby_error
    assert_operator NeuralRuby::DeviceError, :<, NeuralRuby::Error
    assert_operator NeuralRuby::ShapeError, :<, NeuralRuby::Error
    assert_operator NeuralRuby::Error, :<, StandardError
  end

  def test_negative_device_index_is_rejected
    assert_raises(ArgumentError) { NeuralRuby::Device.vulkan(index: -1) }
  end

  def test_unknown_mode_is_a_device_error
    error = assert_raises(NeuralRuby::DeviceError) { NeuralRuby::Device.vulkan(mode: :gpu) }

    assert_match(/unknown Vulkan device mode "gpu"/, error.message)
  end

  def test_handles_have_no_public_allocator
    assert_raises(TypeError) { NeuralRuby::Device.allocate }
    assert_raises(TypeError) { NeuralRuby::Tensor.new }
  end

  def test_out_of_range_index_is_a_device_error
    device = vulkan_device

    error = assert_raises(NeuralRuby::DeviceError) { NeuralRuby::Device.vulkan(index: 1000, mode: device.mode) }
    assert_match(/index 1000 is out of range/, error.message)
  end

  def test_device_reports_its_properties
    device = vulkan_device

    assert_equal 0, device.index
    assert_equal ENV.fetch('NEURALRUBY_VULKAN_MODE').to_sym, device.mode
    assert_includes %i[discrete_gpu integrated_gpu cpu], device.kind
    assert_equal device.name, device.info.fetch(:name)
    assert_operator device.info.fetch(:workgroup_size), :>=, 1
    assert_equal device, NeuralRuby::Device.vulkan(index: 0)
  end
end
