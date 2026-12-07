// SPDX-License-Identifier: GPL-3.0-only

//! Public Rust types shared by the NeuralRuby core and Ruby extension.

use std::{fmt, sync::Arc};

/// An error returned by the NeuralRuby core.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The Vulkan device could not be opened.
    VulkanUnavailable { index: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VulkanUnavailable { index } => {
                write!(formatter, "Vulkan device at index {index} is unavailable")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A cloneable handle to a compute device.
#[derive(Clone, Debug)]
pub struct Device {
    state: Arc<DeviceState>,
}

#[derive(Debug)]
struct DeviceState {
    index: usize,
}

impl Device {
    /// Opens a Vulkan device by index.
    ///
    /// The initial API scaffold returns [`Error::VulkanUnavailable`] until
    /// Vulkan device discovery is implemented.
    pub fn vulkan(index: usize) -> Result<Self, Error> {
        Err(Error::VulkanUnavailable { index })
    }

    /// The index used to open this device.
    pub fn index(&self) -> usize {
        self.state.index
    }
}

/// A tensor handle that retains ownership of its compute device.
#[derive(Debug)]
pub struct Tensor {
    device: Device,
}

impl Tensor {
    /// The device that owns this tensor.
    pub fn device(&self) -> &Device {
        &self.device
    }
}

#[cfg(test)]
mod tests {
    use super::{Device, DeviceState, Error, Tensor};
    use std::sync::Arc;

    #[test]
    fn unavailable_device_retains_the_requested_index() {
        let error = Device::vulkan(3).unwrap_err();

        assert_eq!(error, Error::VulkanUnavailable { index: 3 });
        assert_eq!(error.to_string(), "Vulkan device at index 3 is unavailable");
    }

    #[test]
    fn a_tensor_keeps_its_device_alive() {
        let device = Device {
            state: Arc::new(DeviceState { index: 2 }),
        };
        let state = Arc::downgrade(&device.state);
        let tensor = Tensor {
            device: device.clone(),
        };

        drop(device);

        assert_eq!(tensor.device().index(), 2);
        assert!(state.upgrade().is_some());

        drop(tensor);

        assert!(state.upgrade().is_none());
    }
}
