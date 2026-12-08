# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require 'rake/testtask'
require 'rb_sys/extensiontask'

gemspec = Gem::Specification.load('neural_ruby.gemspec')
RbSys::ExtensionTask.new('neural_ruby', gemspec) do |extension|
  extension.lib_dir = 'lib/neural_ruby'
end

Rake::TestTask.new do |test|
  test.libs << 'lib'
  test.libs << 'test'
  test.pattern = 'test/**/*_test.rb'
end

task test: :compile
task default: :test

desc 'Check that every file declares its copyright and license (requires the reuse tool)'
task :reuse do
  sh 'reuse', 'lint'
end

desc 'Check Markdown documentation for accessibility problems'
task :accessibility do
  ruby '.github/scripts/check_docs_accessibility.rb'
end

SHADERS = FileList['crates/neuralruby/shaders/*.comp']

desc 'Compile GLSL compute shaders to the SPIR-V embedded in the Rust crate (requires glslc)'
task :shaders do
  SHADERS.each do |source|
    sh 'glslc', '--target-env=vulkan1.2', '-O', source, '-o', source.ext('spv')
  end
end

# Runs a command, streams its output and copies it to `log`; fails the task on a non-zero exit.
def run_logged(env, log, *command)
  require 'open3'
  puts "$ #{command.join(' ')}"
  status = File.open(log, 'w') do |file|
    Open3.popen2e(env, *command) do |_stdin, output, wait|
      output.each_line { |line| [$stdout, file].each { |io| io.print(line) } }
      wait.value
    end
  end
  abort "Command failed (#{status.exitstatus}): #{command.join(' ')}" unless status.success?
end

desc 'Run the physical GPU tests and full benchmark, writing reports to tmp/physical-validation'
task physical_validation: :compile do
  report_dir = File.expand_path('tmp/physical-validation')
  mkdir_p report_dir
  report = ->(name) { File.join(report_dir, name) }
  env = { 'NEURALRUBY_VULKAN_MODE' => 'physical', 'NEURALRUBY_BENCH_MODE' => 'full',
          'NEURALRUBY_BENCH_OUTPUT' => report['benchmark.json'] }

  run_logged(env, report['vulkan.txt'], 'vulkaninfo', '--summary')
  unless File.read(report['vulkan.txt']).match?(/deviceType\s*=\s*PHYSICAL_DEVICE_TYPE_(DISCRETE|INTEGRATED)_GPU/)
    abort 'No physical discrete or integrated Vulkan GPU was detected by vulkaninfo.'
  end
  File.write(report['environment.txt'], [`git rev-parse HEAD`, RUBY_DESCRIPTION, `rustc --version --verbose`,
                                         RbConfig::CONFIG.values_at('host_os', 'host_cpu').join(' ')]
                                         .map(&:strip).join("\n"))

  run_logged(env, report['rust-unit.log'], 'cargo', 'test', '--locked', '-p', 'neuralruby')
  run_logged(env, report['ruby-unit.log'], RbConfig.ruby, '-Ilib', '-Itest', '-e',
             'Dir["test/**/*_test.rb"].each { |file| require File.expand_path(file) }')
  run_logged(env, report['bdd.log'], RbConfig.ruby, '-S', 'cucumber', '--tags', '@physical_gpu',
             '--format', 'progress', '--format', 'json', '--out', report['bdd.json'])
  run_logged(env, report['benchmark.log'], 'cargo', 'bench', '--locked', '-p', 'neuralruby', '--bench', 'vulkan')
  puts "Reports written to #{report_dir}"
end

# Runs a step of a peer project's build and names the project and commit when it fails.
def peer_step(peer, dir, *command)
  puts "$ (#{peer.fetch('name')}) #{command.join(' ')}"
  ok = Bundler.with_unbundled_env do
    system({ 'BUNDLE_GEMFILE' => File.join(dir, 'Gemfile') }, *command, chdir: dir)
  end
  abort "#{peer.fetch('name')} #{peer.fetch('commit')}: `#{command.join(' ')}` failed" unless ok
end

# Checks out a peer project at its pinned commit and builds its native extension.
def prepare_peer(peer, dir)
  commit = peer.fetch('commit').to_s
  abort "#{peer.fetch('name')}: pin a full 40-character commit id as a quoted string" unless commit.match?(/\A\h{40}\z/)
  mkdir_p dir
  peer_step(peer, dir, 'git', 'init', '--quiet') unless File.directory?(File.join(dir, '.git'))
  peer_step(peer, dir, 'git', 'fetch', '--quiet', '--depth', '1', peer.fetch('repository'), commit)
  peer_step(peer, dir, 'git', 'checkout', '--quiet', '--detach', commit)
  peer_step(peer, dir, 'bundle', 'install', '--quiet')
  peer_step(peer, dir, 'bundle', 'exec', 'rake', 'compile')
end

desc 'Build the pinned RoboticRuby and RLearningRuby commits and run the shared-script scenarios'
task interoperability: :compile do
  require 'bundler'
  require 'yaml'
  peers = YAML.safe_load_file('.github/interoperability-peers.yml')
  env = peers.each_with_object({}) do |(key, peer), vars|
    dir = File.expand_path("tmp/peers/#{key}")
    prepare_peer(peer, dir)
    vars["#{key.upcase}_LIB"] = File.join(dir, peer.fetch('lib'))
    vars["#{key.upcase}_COMMIT"] = peer.fetch('commit')
  end
  sh env, RbConfig.ruby, '-S', 'cucumber', '--profile', 'interoperability'
end
