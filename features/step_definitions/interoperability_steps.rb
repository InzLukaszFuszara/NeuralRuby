# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

# Runs Ruby scripts with RoboticRuby, NeuralRuby and RLearningRuby on the load
# path, using the peer checkouts prepared by `rake interoperability`.
module InteroperabilityRunner
  PEERS = { 'RoboticRuby' => 'ROBOTICRUBY', 'RLearningRuby' => 'RLEARNINGRUBY' }.freeze

  def peer_load_path
    PEERS.flat_map do |name, prefix|
      lib = ENV.fetch("#{prefix}_LIB") do
        raise "#{prefix}_LIB is not set: run `bundle exec rake interoperability` to build #{name}"
      end
      ['-I', lib]
    end
  end

  def peer_commits
    PEERS.to_h { |name, prefix| [name, ENV.fetch("#{prefix}_COMMIT", nil)] }
  end

  # Runs `body` after requiring the gems in `order` and returns the JSON report it prints.
  def run_shared_script(body, order: %w[robotic_ruby neural_ruby rlearning_ruby])
    script = <<~RUBY
      require 'json'
      #{order.map { |gem| "require '#{gem}'" }.join("\n")}
      report = {}
      #{body}
      puts JSON.generate(report)
    RUBY
    stdout, stderr, status = Open3.capture3(RbConfig.ruby, '-I', ScriptRunner::LIB_DIR, *peer_load_path,
                                            '-e', script)
    raise "Shared Ruby script failed:\n#{stderr}" unless status.success?

    JSON.parse(stdout.lines.last, symbolize_names: true)
  end
end

World(InteroperabilityRunner)

Given('a Ruby process with RoboticRuby, NeuralRuby and RLearningRuby available') do
  peer_load_path
end

When(/\Athe script requires them in the order (.+)\z/) do |order|
  @report = run_shared_script(<<~RUBY, order: order.split(/,\s*/))
    report[:versions] = {
      'RoboticRuby' => (RoboticRuby::VERSION if defined?(RoboticRuby::VERSION)),
      'NeuralRuby' => NeuralRuby::VERSION,
      'RLearningRuby' => RLearningRuby::VERSION
    }
    device = NeuralRuby::Device.vulkan
    sum = NeuralRuby.tensor([1.0, 2.0], device: device) + NeuralRuby.tensor([3.0, 4.0], device: device)
    report[:device] = { mode: device.mode, name: device.name }
    report[:sum] = sum.to_a
  RUBY
end

Then('each gem is identified by its version or pinned commit') do
  identities = @report.fetch(:versions).to_h do |name, version|
    [name.to_s, version || peer_commits[name.to_s]]
  end
  missing = identities.select { |_, identity| identity.to_s.empty? }.keys
  raise "No version or pinned commit for #{missing.join(', ')}" unless missing.empty?

  log("Gem identities: #{identities}")
end

Then('NeuralRuby adds two tensors on the configured device') do
  mode = ENV.fetch('NEURALRUBY_VULKAN_MODE', 'physical')
  device = @report.fetch(:device)
  raise "Expected a #{mode} device, got #{device}" unless device.fetch(:mode) == mode
  raise "Expected [4.0, 6.0], got #{@report[:sum]}" unless @report.fetch(:sum) == [4.0, 6.0]
end

Given(/\Aan ideal RoboticRuby world at (\S+) m with a (\S+) s time step\z/) do |height, step|
  @world_setup = "world = RoboticRuby::World.new(:ideal, #{Float(height)}, #{Float(step)})"
end

Given(%r{\Athe script commands (.+) m/s and uses the height changes as rewards\z}) do |commands|
  @commands = commands.split(/,\s*|\s+and\s+/).map { |value| Float(value) }
end

When(/\ARLearningRuby computes discounted tensor returns with discount (\S+) on a NeuralRuby device\z/) do |gamma|
  @report = run_shared_script(<<~RUBY)
    #{@world_setup}
    height = world.state.fetch(:height_m)
    rewards = #{@commands.inspect}.map do |velocity|
      next_height = world.step(velocity).fetch(:height_m)
      reward = next_height - height
      height = next_height
      reward
    end
    device = NeuralRuby::Device.vulkan
    returns = RLearningRuby.discounted_tensor_returns(NeuralRuby.tensor(rewards, device: device),
                                                      gamma: #{Float(gamma)})
    report[:same_device] = returns.device == device
    report[:returns] = returns.to_a
  RUBY
end

Then('the returned tensor stays on that device and reads back as {list}') do |expected|
  raise 'Expected the returns on the rewards device' unless @report.fetch(:same_device)
  raise "Expected #{expected}, got #{@report[:returns]}" unless @report.fetch(:returns) == expected
end
