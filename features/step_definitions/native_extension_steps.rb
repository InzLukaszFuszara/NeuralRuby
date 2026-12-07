# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

When('I require NeuralRuby from Ruby') do
  require 'neural_ruby'
end

Then('the native device and tensor interfaces are available') do
  unless NeuralRuby::Device.method(:vulkan).source_location.nil? &&
         NeuralRuby::Tensor.instance_method(:device).source_location.nil?
    raise 'Expected the device and tensor interfaces to be defined by the native extension'
  end
end
