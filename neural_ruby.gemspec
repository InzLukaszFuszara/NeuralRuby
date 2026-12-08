# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require_relative 'lib/neural_ruby/version'

Gem::Specification.new do |spec|
  spec.name = 'neural_ruby'
  spec.version = NeuralRuby::VERSION
  spec.summary = 'Ruby bindings for the NeuralRuby neural-network framework'
  spec.authors = ['NeuralRuby contributors']
  spec.homepage = 'https://github.com/InzLukaszFuszara/NeuralRuby'
  spec.license = 'GPL-3.0-only'
  spec.required_ruby_version = '>= 3.3'
  spec.files = Dir['lib/**/*.rb', 'crates/**/{Cargo.toml,*.rs,*.comp,*.spv}',
                   'ext/**/{Cargo.toml,extconf.rb,*.rs}'] +
               %w[Cargo.toml Cargo.lock LICENSE LICENSES/GPL-3.0-only.txt LICENSES/CC-BY-SA-4.0.txt README.md]
  spec.extensions = ['ext/neural_ruby/extconf.rb']
  spec.add_dependency 'rb_sys', '~> 0.9'
end
