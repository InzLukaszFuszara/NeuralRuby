// SPDX-License-Identifier: GPL-3.0-only

use std::{fmt, time::Duration};

use crate::{Device, Error, Result, device::Counters, vulkan::Allocation};

/// The element type of a tensor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DType {
    /// IEEE 754 binary32.
    #[default]
    F32,
}

impl DType {
    /// Size of one element in bytes.
    pub fn size(self) -> usize {
        match self {
            Self::F32 => 4,
        }
    }

    /// The lowercase name used by the Ruby API.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::F32 => "f32",
        }
    }
}

impl fmt::Display for DType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A contiguous tensor stored on a Vulkan device.
///
/// Release `0.0.1` supports non-empty one-dimensional `f32` tensors. A tensor
/// keeps its device alive. Results stay on the device until [`Tensor::to_vec`]
/// waits for them and copies them to host memory.
#[derive(Debug)]
pub struct Tensor {
    device: Device,
    allocation: Allocation,
    shape: Vec<usize>,
}

impl Tensor {
    /// Uploads `data` as a one-dimensional `f32` tensor on `device`.
    pub fn from_slice(device: &Device, data: &[f32]) -> Result<Self> {
        let tensor = Self::uninitialized(device, data.len())?;
        device.state.context.upload(&tensor.allocation, data)?;
        Counters::record(&device.state.counters.uploads);
        Ok(tensor)
    }

    fn uninitialized(device: &Device, len: usize) -> Result<Self> {
        check_len(len, device.info().max_tensor_elements)?;
        Ok(Self {
            device: device.clone(),
            allocation: device.state.context.allocate_storage(len)?,
            shape: vec![len],
        })
    }

    /// The device that owns this tensor.
    pub fn device(&self) -> &Device {
        &self.device
    }

    /// The size of each dimension.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// The number of elements, `N = ∏ dᵢ`.
    pub fn numel(&self) -> usize {
        self.shape.iter().product()
    }

    /// The element type.
    pub fn dtype(&self) -> DType {
        DType::F32
    }

    /// Elementwise sum `cᵢ = aᵢ + bᵢ`, computed on the GPU.
    pub fn add(&self, other: &Tensor) -> Result<Tensor> {
        self.add_profiled(other).map(|(tensor, _)| tensor)
    }

    /// Like [`Tensor::add`], also returning the GPU execution time measured
    /// with Vulkan timestamps when the queue supports them.
    pub fn add_profiled(&self, other: &Tensor) -> Result<(Tensor, Option<Duration>)> {
        if !self.device.same_device(&other.device) {
            return Err(Error::DeviceMismatch);
        }
        if self.shape != other.shape {
            return Err(Error::ShapeMismatch {
                left: self.shape.clone(),
                right: other.shape.clone(),
            });
        }
        let output = Self::uninitialized(&self.device, self.numel())?;
        let state = &self.device.state;
        let gpu_time = state.context.add(
            &self.allocation,
            &other.allocation,
            &output.allocation,
            self.numel(),
        )?;
        Counters::record(&state.counters.dispatches);
        Ok((output, gpu_time))
    }

    /// Waits for pending work and copies the values to host memory.
    pub fn to_vec(&self) -> Result<Vec<f32>> {
        let state = &self.device.state;
        let values = state.context.readback(&self.allocation, self.numel())?;
        Counters::record(&state.counters.readbacks);
        Ok(values)
    }
}

impl Drop for Tensor {
    fn drop(&mut self) {
        self.device.state.context.release(&self.allocation);
    }
}

/// Validates the element count of a new tensor and returns its size in bytes.
pub(crate) fn check_len(elements: usize, max_elements: usize) -> Result<u64> {
    if elements == 0 {
        return Err(Error::EmptyTensor);
    }
    let too_large = || Error::TensorTooLarge {
        elements,
        max_elements,
    };
    if elements > max_elements {
        return Err(too_large());
    }
    elements
        .checked_mul(DType::F32.size())
        .and_then(|bytes| u64::try_from(bytes).ok())
        .ok_or_else(too_large)
}

#[cfg(test)]
mod tests {
    use super::{DType, check_len};
    use crate::Error;

    #[test]
    fn empty_tensors_are_rejected() {
        assert_eq!(check_len(0, 16), Err(Error::EmptyTensor));
    }

    #[test]
    fn buffer_size_overflow_is_rejected() {
        assert_eq!(check_len(16, 16), Ok(64));
        assert_eq!(
            check_len(17, 16),
            Err(Error::TensorTooLarge {
                elements: 17,
                max_elements: 16
            })
        );
        assert_eq!(
            check_len(usize::MAX, usize::MAX),
            Err(Error::TensorTooLarge {
                elements: usize::MAX,
                max_elements: usize::MAX
            })
        );
    }

    #[test]
    fn tensors_from_separately_opened_devices_are_rejected() {
        use crate::{
            Device, DeviceMode, Tensor,
            device::{Counters, DeviceState},
            vulkan::Context,
        };
        use std::sync::Arc;

        if std::env::var_os(DeviceMode::ENV).is_none() {
            eprintln!("skipped: set {} to run Vulkan tests", DeviceMode::ENV);
            return;
        }
        // Bypass the device registry to get two Vulkan devices on one adapter.
        let open = || Device {
            state: Arc::new(DeviceState {
                context: Context::open(DeviceMode::from_env().unwrap(), 0).unwrap(),
                counters: Counters::default(),
            }),
        };
        let (first, second) = (open(), open());
        let a = Tensor::from_slice(&first, &[1.0]).unwrap();
        let b = Tensor::from_slice(&second, &[2.0]).unwrap();

        assert_eq!(a.add(&b).unwrap_err(), Error::DeviceMismatch);
        assert_eq!(second.stats().dispatches, 0);
    }

    #[test]
    fn f32_is_four_bytes() {
        assert_eq!(DType::F32.size(), 4);
        assert_eq!(DType::F32.to_string(), "f32");
    }
}
