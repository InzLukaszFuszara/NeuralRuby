# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

Given('a physical Vulkan compute device') do
  @device_options = { index: 0, mode: :physical }
  @env = {}
end

Given('the Vulkan device selected by NEURALRUBY_VULKAN_MODE') do
  skip_this_scenario('NEURALRUBY_VULKAN_MODE is not set') unless ENV['NEURALRUBY_VULKAN_MODE']
  @device_options = { index: 0 }
  @env = {}
end

Given('two f32 tensors {list} and {list} resident on that device') do |lhs, rhs|
  @operands = [lhs, rhs]
end

Given('a test process whose Vulkan adapter discovery exposes no physical compute device') do
  missing = File.join(Dir.tmpdir, 'neuralruby-missing-icd.json')
  @env = { 'VK_DRIVER_FILES' => missing, 'VK_ICD_FILENAMES' => missing, 'NEURALRUBY_VULKAN_MODE' => 'physical' }
  @device_options = { index: 0 }
end

When('the Ruby script adds the tensors and reads the result') do
  lhs, rhs = @operands
  @report = run_neural_ruby_script(<<~RUBY, env: @env, device_options: @device_options)
    a = NeuralRuby.tensor(#{lhs.inspect}, dtype: :f32, device: device)
    b = NeuralRuby.tensor(#{rhs.inspect}, dtype: :f32, device: device)
    report[:result] = (a + b).to_a
  RUBY
end

When('a Ruby script requests a Vulkan device') do
  @report = run_neural_ruby_script('', env: @env, device_options: @device_options)
end

Then('it receives {list}') do |expected|
  raise "Unexpected error: #{@report[:error]}" if @report[:error]
  raise "Expected #{expected}, got #{@report[:result]}" unless @report[:result] == expected
end

Then(/\Ait receives (NeuralRuby::\w+)\z/) do |error_class|
  actual = @report.dig(:error, :class)
  raise "Expected #{error_class}, got #{actual.inspect} (#{@report})" unless actual == error_class
end

Then(/\Athe trace records a Vulkan compute dispatch on that( physical)? device\z/) do |physical|
  stats = @report.fetch(:stats)
  completed = stats[:dispatches].positive? && stats[:readbacks].positive?
  raise "Expected a compute dispatch and a readback: #{stats}" unless completed

  kind = @report.dig(:device, :kind)
  if physical && !%w[discrete_gpu integrated_gpu].include?(kind)
    raise "Expected a physical GPU, got #{kind} #{@report.dig(:device, :name)}"
  end
end
