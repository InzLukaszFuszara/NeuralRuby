# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require 'minitest/autorun'
require 'neural_ruby'

# Tests the public boundary without requiring a Vulkan loader or GPU.
class DeviceTest < Minitest::Test
  def test_rust_device_error_becomes_a_specific_ruby_exception
    error = assert_raises(NeuralRuby::DeviceError) { NeuralRuby::Device.vulkan(index: 3) }

    assert_kind_of NeuralRuby::Error, error
    assert_equal 'Vulkan device at index 3 is unavailable', error.message
  end

  def test_omitting_the_index_uses_device_zero
    error = assert_raises(NeuralRuby::DeviceError) { NeuralRuby::Device.vulkan }

    assert_equal 'Vulkan device at index 0 is unavailable', error.message
  end

  def test_negative_device_index_is_rejected
    assert_raises(ArgumentError) { NeuralRuby::Device.vulkan(index: -1) }
  end

  def test_handles_have_no_public_allocator
    assert_raises(TypeError) { NeuralRuby::Device.allocate }
    assert_raises(TypeError) { NeuralRuby::Tensor.new }
  end
end
