// SPDX-License-Identifier: GPL-3.0-only

//! Vulkan benchmark of `f32` vector addition through the Rust and Ruby APIs.
//!
//! `NEURALRUBY_BENCH_MODE` selects `smoke` (short run without thresholds) or
//! `full` (default). The JSON report goes to `NEURALRUBY_BENCH_OUTPUT`,
//! by default `target/neuralruby-bench.json`. The Ruby half runs
//! `benches/add.rb` when the native extension has been compiled with
//! `bundle exec rake compile`.

use std::{
    fmt::Write as _,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

use neuralruby::{Device, Tensor};

const LENGTHS: [usize; 3] = [1_024, 65_536, 1_048_576];

struct Plan {
    mode: &'static str,
    lengths: &'static [usize],
    warmup: usize,
    repetitions: usize,
}

#[derive(Default)]
struct Run {
    upload: Duration,
    dispatch: Duration,
    kernel: Option<Duration>,
    readback: Duration,
    end_to_end: Duration,
}

fn main() {
    if std::env::args().any(|argument| argument == "--list") {
        println!("vulkan: benchmark");
        return;
    }
    let plan = match std::env::var("NEURALRUBY_BENCH_MODE").as_deref() {
        Ok("smoke") => Plan {
            mode: "smoke",
            lengths: &LENGTHS[..2],
            warmup: 1,
            repetitions: 3,
        },
        Ok("full") | Err(_) => Plan {
            mode: "full",
            lengths: &LENGTHS,
            warmup: 5,
            repetitions: 50,
        },
        Ok(other) => panic!("NEURALRUBY_BENCH_MODE must be smoke or full, not {other:?}"),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::env::var_os("NEURALRUBY_BENCH_OUTPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target/neuralruby-bench.json"));

    let device =
        Device::vulkan(0).unwrap_or_else(|error| panic!("cannot open the device: {error}"));
    let mut samples = Vec::new();
    for &len in plan.lengths {
        samples.push(rust_sample(&device, &plan, len));
        eprintln!("rust add_f32 {len}: done");
    }
    let ruby = ruby_samples(&root, &plan);
    let mut ruby_status = "\"ok\"".to_owned();
    match ruby {
        Ok(json) => samples.push(json),
        Err(reason) => {
            eprintln!("ruby samples skipped: {reason}");
            ruby_status = json_string(&reason);
        }
    }

    let report = format!(
        "{{\"schema\":1,\"benchmark\":\"vulkan\",\"mode\":{},\"environment\":{},\"ruby_status\":{},\"samples\":[{}]}}\n",
        json_string(plan.mode),
        environment(&device, &root),
        ruby_status,
        samples.join(","),
    );
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent).expect("create the report directory");
    }
    std::fs::write(&output, report).expect("write the benchmark report");
    eprintln!("report written to {}", output.display());
}

fn input(len: usize, offset: f32) -> Vec<f32> {
    (0..len).map(|i| (i % 1024) as f32 * 0.5 + offset).collect()
}

fn run_once(device: &Device, lhs: &[f32], rhs: &[f32]) -> (Run, Vec<f32>) {
    let start = Instant::now();
    let a = Tensor::from_slice(device, lhs).expect("upload");
    let b = Tensor::from_slice(device, rhs).expect("upload");
    let uploaded = Instant::now();
    let (sum, kernel) = a.add_profiled(&b).expect("add");
    let dispatched = Instant::now();
    let values = sum.to_vec().expect("readback");
    let finished = Instant::now();
    let run = Run {
        upload: uploaded - start,
        dispatch: dispatched - uploaded,
        kernel,
        readback: finished - dispatched,
        end_to_end: finished - start,
    };
    (run, values)
}

fn rust_sample(device: &Device, plan: &Plan, len: usize) -> String {
    let lhs = input(len, 1.0);
    let rhs = input(len, -3.0);
    let (first, values) = run_once(device, &lhs, &rhs);
    let expected = lhs.iter().zip(&rhs).map(|(a, b)| a + b);
    assert!(
        values.iter().copied().eq(expected),
        "the GPU result differs from the reference for length {len}"
    );
    for _ in 0..plan.warmup {
        run_once(device, &lhs, &rhs);
    }
    let runs: Vec<Run> = (0..plan.repetitions)
        .map(|_| run_once(device, &lhs, &rhs).0)
        .collect();

    let metric = |select: &dyn Fn(&Run) -> Option<Duration>| {
        let durations: Option<Vec<_>> = runs.iter().map(select).collect();
        durations.map(|durations| durations.iter().map(Duration::as_nanos).collect::<Vec<_>>())
    };
    let metrics = [
        ("upload_ns", metric(&|run| Some(run.upload))),
        ("dispatch_ns", metric(&|run| Some(run.dispatch))),
        ("kernel_ns", metric(&|run| run.kernel)),
        ("readback_ns", metric(&|run| Some(run.readback))),
        ("end_to_end_ns", metric(&|run| Some(run.end_to_end))),
    ];
    let first_run = [
        ("upload_ns", Some(first.upload)),
        ("dispatch_ns", Some(first.dispatch)),
        ("kernel_ns", first.kernel),
        ("readback_ns", Some(first.readback)),
        ("end_to_end_ns", Some(first.end_to_end)),
    ];
    sample_json("rust", len, plan, &first_run, &metrics)
}

fn sample_json(
    api: &str,
    len: usize,
    plan: &Plan,
    first_run: &[(&str, Option<Duration>)],
    metrics: &[(&str, Option<Vec<u128>>)],
) -> String {
    let mut json = format!(
        "{{\"api\":{},\"operation\":\"add_f32\",\"elements\":{len},\"warmup\":{},\"repetitions\":{},\"first_run\":{{",
        json_string(api),
        plan.warmup,
        plan.repetitions
    );
    let first: Vec<_> = first_run
        .iter()
        .map(|(name, value)| {
            let value = value.map_or("null".into(), |value| value.as_nanos().to_string());
            format!("\"{name}\":{value}")
        })
        .collect();
    json.push_str(&first.join(","));
    json.push_str("},\"metrics\":{");
    let mut throughput = String::from("null");
    let mut kernel_throughput = String::from("null");
    let entries: Vec<_> = metrics
        .iter()
        .map(|(name, samples)| {
            let Some(samples) = samples else {
                return format!("\"{name}\":null");
            };
            let summary = Summary::new(samples);
            let per_second = len as f64 * 1e9 / summary.median as f64;
            match *name {
                "end_to_end_ns" => throughput = format!("{per_second:.1}"),
                "kernel_ns" => kernel_throughput = format!("{per_second:.1}"),
                _ => {}
            }
            format!("\"{name}\":{}", summary.to_json(samples))
        })
        .collect();
    json.push_str(&entries.join(","));
    let _ = write!(
        json,
        "}},\"elements_per_second\":{{\"end_to_end\":{throughput},\"kernel\":{kernel_throughput}}}}}"
    );
    json
}

struct Summary {
    median: u128,
    p95: u128,
    min: u128,
    max: u128,
}

impl Summary {
    fn new(samples: &[u128]) -> Self {
        let mut sorted = samples.to_vec();
        sorted.sort_unstable();
        let n = sorted.len();
        let median = if n % 2 == 1 {
            sorted[n / 2]
        } else {
            (sorted[n / 2 - 1] + sorted[n / 2]) / 2
        };
        // Nearest-rank percentile: the smallest value with at least 95% of samples at or below it.
        let p95 = sorted[(n * 95).div_ceil(100).max(1) - 1];
        Self {
            median: median.max(1),
            p95,
            min: sorted[0],
            max: sorted[n - 1],
        }
    }

    fn to_json(&self, samples: &[u128]) -> String {
        let raw: Vec<_> = samples.iter().map(u128::to_string).collect();
        format!(
            "{{\"median\":{},\"p95\":{},\"min\":{},\"max\":{},\"samples\":[{}]}}",
            self.median,
            self.p95,
            self.min,
            self.max,
            raw.join(",")
        )
    }
}

fn ruby_samples(root: &Path, plan: &Plan) -> Result<String, String> {
    if !root.join("lib/neural_ruby/neural_ruby.so").exists() {
        return Err("the Ruby extension is not compiled; run bundle exec rake compile".into());
    }
    let lengths: Vec<_> = plan.lengths.iter().map(usize::to_string).collect();
    let output = Command::new("ruby")
        .current_dir(root)
        .args(["-I", "lib", "crates/neuralruby/benches/add.rb"])
        .arg(lengths.join(","))
        .arg(plan.warmup.to_string())
        .arg(plan.repetitions.to_string())
        .output()
        .map_err(|error| format!("cannot run ruby: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "the Ruby benchmark failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let json = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let json = json.trim();
    // add.rb prints a JSON array; its elements are spliced into `samples`.
    json.strip_prefix('[')
        .and_then(|json| json.strip_suffix(']'))
        .filter(|json| !json.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "the Ruby benchmark printed no samples".into())
}

fn command_line(program: &str, args: &[&str], root: &Path) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn environment(device: &Device, root: &Path) -> String {
    let info = device.info();
    let optional = |value: Option<String>| value.map_or("null".into(), |value| json_string(&value));
    let commit = std::env::var("GITHUB_SHA")
        .ok()
        .or_else(|| command_line("git", &["rev-parse", "HEAD"], root));
    format!(
        "{{\"commit\":{},\"os\":{},\"rustc\":{},\"ruby\":{},\"profile\":{},\"device\":{{\"index\":{},\"mode\":{},\"name\":{},\"kind\":{},\"vendor_id\":{},\"device_id\":{},\"api_version\":{},\"driver_version\":{},\"driver_name\":{},\"driver_info\":{},\"workgroup_size\":{},\"gpu_timestamps\":{}}}}}",
        optional(commit),
        optional(command_line("uname", &["-srm"], root)),
        optional(command_line("rustc", &["--version"], root)),
        optional(command_line("ruby", &["--version"], root)),
        json_string(if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }),
        info.index,
        json_string(info.mode.as_str()),
        json_string(&info.name),
        json_string(info.kind.as_str()),
        info.vendor_id,
        info.device_id,
        json_string(&info.api_version),
        info.driver_version,
        json_string(&info.driver_name),
        json_string(&info.driver_info),
        info.workgroup_size,
        info.gpu_timestamps,
    )
}

fn json_string(value: &str) -> String {
    let mut json = String::with_capacity(value.len() + 2);
    json.push('"');
    for character in value.chars() {
        match character {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            character if character.is_control() => {
                let _ = write!(json, "\\u{:04x}", character as u32);
            }
            character => json.push(character),
        }
    }
    json.push('"');
    json
}
