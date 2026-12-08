# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require_relative 'test_helper'

# Tests f32 tensors, transfers and addition on the configured Vulkan device.
class TensorTest < Minitest::Test
  include VulkanTestHelper

  def setup
    @device = vulkan_device
  end

  def tensor(values)
    NeuralRuby.tensor(values, dtype: :f32, device: @device)
  end

  def test_upload_and_readback_round_trip
    values = tensor([1.0, 2.0])

    assert_equal [1.0, 2.0], values.to_a
    assert_equal [2], values.shape
    assert_equal 2, values.numel
    assert_equal :f32, values.dtype
    assert_equal @device, values.device
  end

  def test_adds_two_tensors_on_the_device
    before = @device.stats

    sum = tensor([1.0, 2.0]) + tensor([3.0, 4.0])

    assert_equal [4.0, 6.0], sum.to_a
    assert_operator @device.stats.fetch(:dispatches), :>, before.fetch(:dispatches)
  end

  def test_length_not_divisible_by_the_workgroup_size
    length = (@device.info.fetch(:workgroup_size) * 2) + 3
    lhs = Array.new(length) { |i| i * 0.25 }
    rhs = Array.new(length) { |i| 2.0 - i }

    sum = tensor(lhs).add(tensor(rhs)).to_a

    expected = lhs.zip(rhs).map { |a, b| (a + b).to_f }
    assert_equal expected, sum
  end

  def test_integers_are_converted_to_f32
    assert_equal [0.5, 3.0], tensor([0.5, 3]).to_a
  end

  def test_mismatched_lengths_raise_a_shape_error
    error = assert_raises(NeuralRuby::ShapeError) { tensor([1.0, 2.0]) + tensor([1.0]) }

    assert_equal 'shapes [2] and [1] are incompatible', error.message
  end

  def test_empty_tensor_raises_a_shape_error
    assert_raises(NeuralRuby::ShapeError) { tensor([]) }
  end

  def test_invalid_arguments
    assert_raises(ArgumentError) { tensor([[1.0]]) }
    assert_raises(ArgumentError) { NeuralRuby.tensor([1.0], dtype: :f64, device: @device) }
    assert_raises(ArgumentError) { NeuralRuby.tensor([1.0]) }
    assert_raises(TypeError) { tensor(['1.0']) }
    assert_raises(TypeError) { tensor([1.0]) + 1 }
  end
end
