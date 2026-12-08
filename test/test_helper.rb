# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require 'minitest/autorun'
require 'open3'
require 'rbconfig'
require 'neural_ruby'

# Helpers shared by tests that may need a Vulkan device.
module VulkanTestHelper
  LIB_DIR = File.expand_path('../lib', __dir__)

  # Returns device 0 when NEURALRUBY_VULKAN_MODE is set, otherwise skips the test.
  def vulkan_device
    skip 'set NEURALRUBY_VULKAN_MODE to run tests on a Vulkan device' unless ENV['NEURALRUBY_VULKAN_MODE']

    NeuralRuby::Device.vulkan(index: 0)
  end

  # Runs Ruby code in a new process whose Vulkan loader finds no driver.
  def run_without_vulkan_driver(code)
    missing = File.join(Dir.tmpdir, 'neuralruby-missing-icd.json')
    env = { 'VK_DRIVER_FILES' => missing, 'VK_ICD_FILENAMES' => missing, 'NEURALRUBY_VULKAN_MODE' => nil }
    Open3.capture3(env, RbConfig.ruby, '-I', LIB_DIR, '-e', "require 'neural_ruby'\n#{code}")
  end
end
