# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require 'json'
require 'open3'
require 'rbconfig'
require 'tmpdir'

ParameterType(
  name: 'list',
  regexp: /\[[^\]]*\]/,
  type: Array,
  transformer: ->(text) { JSON.parse(text) }
)

# Runs Ruby scripts that use NeuralRuby in a separate process, so that each
# scenario covers loading the native extension and reporting errors.
module ScriptRunner
  LIB_DIR = File.expand_path('../../lib', __dir__)

  # Runs `body` after selecting a device and prints a JSON report on stdout.
  def run_neural_ruby_script(body, env: {}, device_options: {})
    script = <<~RUBY
      require 'json'
      require 'neural_ruby'
      report = {}
      begin
        device = NeuralRuby::Device.vulkan(**#{device_options.inspect})
        report[:device] = device.info
        #{body}
        report[:stats] = device.stats
      rescue StandardError => e
        report[:error] = { class: e.class.name, message: e.message }
      end
      puts JSON.generate(report)
    RUBY
    stdout, stderr, status = Open3.capture3(env, RbConfig.ruby, '-I', LIB_DIR, '-e', script)
    raise "Ruby script failed:\n#{stderr}" unless status.success?

    JSON.parse(stdout.lines.last, symbolize_names: true)
  end
end

World(ScriptRunner)
