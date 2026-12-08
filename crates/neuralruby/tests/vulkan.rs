// SPDX-License-Identifier: GPL-3.0-only

//! Tests that run on a Vulkan device.
//!
//! They run when `NEURALRUBY_VULKAN_MODE` is set (`software` for Mesa
//! Lavapipe in CI, `physical` with `rake physical_validation` on a GPU) and are skipped otherwise.

use neuralruby::{DType, Device, DeviceMode, Error, Tensor};

fn device() -> Option<Device> {
    if std::env::var_os(DeviceMode::ENV).is_none() {
        eprintln!("skipped: set {} to run Vulkan tests", DeviceMode::ENV);
        return None;
    }
    Some(Device::vulkan(0).expect("the configured Vulkan device must open"))
}

#[test]
fn upload_and_readback_round_trip() {
    let Some(gpu) = device() else { return };
    let tensor = Tensor::from_slice(&gpu, &[1.0, 2.0]).unwrap();

    assert_eq!(tensor.shape(), [2]);
    assert_eq!(tensor.numel(), 2);
    assert_eq!(tensor.dtype(), DType::F32);
    assert_eq!(tensor.to_vec().unwrap(), [1.0, 2.0]);
}

#[test]
fn adds_two_vectors_on_the_device() {
    let Some(gpu) = device() else { return };
    let before = gpu.stats();
    let a = Tensor::from_slice(&gpu, &[1.0, 2.0]).unwrap();
    let b = Tensor::from_slice(&gpu, &[3.0, 4.0]).unwrap();

    let sum = a.add(&b).unwrap();

    assert_eq!(sum.to_vec().unwrap(), [4.0, 6.0]);
    let after = gpu.stats();
    assert!(after.dispatches > before.dispatches);
    assert!(after.uploads >= before.uploads + 2);
    assert!(after.readbacks > before.readbacks);
}

#[test]
fn covers_the_tail_of_the_last_workgroup() {
    let Some(gpu) = device() else { return };
    let len = gpu.info().workgroup_size as usize * 3 + 7;
    let lhs: Vec<f32> = (0..len).map(|i| i as f32 * 0.5).collect();
    let rhs: Vec<f32> = (0..len).map(|i| 1.0 - i as f32).collect();
    let expected: Vec<f32> = lhs.iter().zip(&rhs).map(|(a, b)| a + b).collect();

    let a = Tensor::from_slice(&gpu, &lhs).unwrap();
    let b = Tensor::from_slice(&gpu, &rhs).unwrap();
    let (sum, gpu_time) = a.add_profiled(&b).unwrap();

    // IEEE 754 addition is correctly rounded, so the GPU result is exact.
    assert_eq!(sum.to_vec().unwrap(), expected);
    assert_eq!(gpu_time.is_some(), gpu.info().gpu_timestamps);
}

#[test]
fn propagates_special_values() {
    let Some(gpu) = device() else { return };
    let a = Tensor::from_slice(&gpu, &[f32::INFINITY, f32::NAN, -0.0, f32::MAX]).unwrap();
    let b = Tensor::from_slice(&gpu, &[1.0, 1.0, -0.0, f32::MAX]).unwrap();

    let sum = a.add(&b).unwrap().to_vec().unwrap();

    assert_eq!(sum[0], f32::INFINITY);
    assert!(sum[1].is_nan());
    assert!(sum[2] == 0.0 && sum[2].is_sign_negative());
    assert_eq!(sum[3], f32::INFINITY);
}

#[test]
fn rejects_empty_and_mismatched_tensors() {
    let Some(gpu) = device() else { return };
    assert_eq!(
        Tensor::from_slice(&gpu, &[]).unwrap_err(),
        Error::EmptyTensor
    );

    let a = Tensor::from_slice(&gpu, &[1.0, 2.0]).unwrap();
    let b = Tensor::from_slice(&gpu, &[1.0, 2.0, 3.0]).unwrap();

    assert_eq!(
        a.add(&b).unwrap_err(),
        Error::ShapeMismatch {
            left: vec![2],
            right: vec![3]
        }
    );
}

#[test]
fn reopening_a_device_returns_the_same_handle() {
    let Some(gpu) = device() else { return };
    let again = Device::vulkan(gpu.index()).unwrap();

    assert_eq!(gpu, again);
    let a = Tensor::from_slice(&gpu, &[1.0]).unwrap();
    let b = Tensor::from_slice(&again, &[2.0]).unwrap();
    assert_eq!(a.add(&b).unwrap().to_vec().unwrap(), [3.0]);
}

#[test]
fn reports_an_out_of_range_index() {
    let Some(gpu) = device() else { return };
    let mode = gpu.info().mode;

    let error = Device::vulkan_with_mode(1000, mode).unwrap_err();

    assert!(matches!(
        error,
        Error::DeviceIndexOutOfRange { index: 1000, .. }
    ));
    assert!(error.is_device_error());
}

#[test]
fn a_tensor_keeps_its_device_alive() {
    let Some(gpu) = device() else { return };
    let tensor = Tensor::from_slice(&gpu, &[5.0]).unwrap();
    let index = gpu.index();

    drop(gpu);

    assert_eq!(tensor.device().index(), index);
    assert_eq!(tensor.to_vec().unwrap(), [5.0]);
}

#[test]
fn rejects_tensors_from_different_devices() {
    let Some(gpu) = device() else { return };
    let other_mode = match gpu.info().mode {
        DeviceMode::Physical => DeviceMode::Software,
        DeviceMode::Software => DeviceMode::Physical,
    };
    // A second device exists when a GPU machine also has Mesa Lavapipe installed.
    let Ok(other) = Device::vulkan_with_mode(0, other_mode) else {
        eprintln!("skipped: no {other_mode} Vulkan device to pair with");
        return;
    };
    let a = Tensor::from_slice(&gpu, &[1.0]).unwrap();
    let b = Tensor::from_slice(&other, &[2.0]).unwrap();

    let error = a.add(&b).unwrap_err();

    assert_eq!(error, Error::DeviceMismatch);
    assert!(error.is_device_error());
}
