# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

require 'mkmf'
require 'rb_sys/mkmf'

create_rust_makefile('neural_ruby/neural_ruby') do |config|
  config.extra_cargo_args = ['--locked']
end
