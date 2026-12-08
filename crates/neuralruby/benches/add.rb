# frozen_string_literal: true

# SPDX-License-Identifier: GPL-3.0-only

# Measures f32 vector addition through the Ruby API. Called by the `vulkan`
# Cargo benchmark with: lengths (comma separated), warm-up runs, repetitions.
# Prints a JSON array of samples in the same format as the Rust samples.

require 'json'
require 'neural_ruby'

lengths = ARGV.fetch(0).split(',').map { Integer(_1) }
warmup = Integer(ARGV.fetch(1))
repetitions = Integer(ARGV.fetch(2))
device = NeuralRuby::Device.vulkan(index: 0)

def clock = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)

def run_once(device, lhs, rhs)
  start = clock
  a = NeuralRuby.tensor(lhs, dtype: :f32, device: device)
  b = NeuralRuby.tensor(rhs, dtype: :f32, device: device)
  uploaded = clock
  sum = a + b
  dispatched = clock
  values = sum.to_a
  finished = clock
  times = { upload_ns: uploaded - start, dispatch_ns: dispatched - uploaded, kernel_ns: nil,
            readback_ns: finished - dispatched, end_to_end_ns: finished - start }
  [times, values]
end

def summary(samples)
  sorted = samples.sort
  n = sorted.size
  median = n.odd? ? sorted[n / 2] : (sorted[(n / 2) - 1] + sorted[n / 2]) / 2
  { median: [median, 1].max, p95: sorted[[((n * 95) + 99) / 100, 1].max - 1], min: sorted.first, max: sorted.last,
    samples: samples }
end

def sample(device, length, warmup, repetitions)
  lhs = Array.new(length) { |i| ((i % 1024) * 0.5) + 1.0 }
  rhs = Array.new(length) { |i| ((i % 1024) * 0.5) - 3.0 }
  first, values = run_once(device, lhs, rhs)
  expected = lhs.zip(rhs).map { |a, b| a + b }
  raise "the GPU result differs from the reference for length #{length}" unless values == expected

  warmup.times { run_once(device, lhs, rhs) }
  runs = Array.new(repetitions) { run_once(device, lhs, rhs).first }
  metrics = first.keys.to_h do |name|
    [name, name == :kernel_ns ? nil : summary(runs.map { _1.fetch(name) })]
  end
  end_to_end = (length * 1e9 / metrics.dig(:end_to_end_ns, :median)).round(1)
  { api: 'ruby', operation: 'add_f32', elements: length, warmup: warmup, repetitions: repetitions,
    first_run: first, metrics: metrics, elements_per_second: { end_to_end: end_to_end, kernel: nil } }
end

puts JSON.generate(lengths.map { sample(device, _1, warmup, repetitions) })
