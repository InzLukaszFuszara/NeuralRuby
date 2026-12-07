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
  test.pattern = 'test/**/*_test.rb'
end

task test: :compile
task default: :test
