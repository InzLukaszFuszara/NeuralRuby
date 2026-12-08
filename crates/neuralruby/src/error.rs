// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;

use crate::DeviceMode;

/// An error returned by the NeuralRuby core.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The Vulkan loader or a Vulkan 1.2 instance is unavailable.
    VulkanUnavailable { reason: String },
    /// `NEURALRUBY_VULKAN_MODE` holds an unknown value.
    InvalidDeviceMode { value: String },
    /// Device discovery found no device allowed by the mode.
    NoDevice { mode: DeviceMode },
    /// The requested index is outside the list of eligible devices.
    DeviceIndexOutOfRange {
        index: usize,
        available: usize,
        mode: DeviceMode,
    },
    /// The selected device lacks a feature that NeuralRuby requires.
    UnsupportedDevice { name: String, reason: String },
    /// A Vulkan call failed.
    Vulkan {
        operation: &'static str,
        code: i32,
        name: String,
    },
    /// Tensors that take part in one operation live on different devices.
    DeviceMismatch,
    /// A tensor needs at least one element.
    EmptyTensor,
    /// The tensor does not fit in one storage buffer of the device.
    TensorTooLarge {
        elements: usize,
        max_elements: usize,
    },
    /// Operand shapes are incompatible.
    ShapeMismatch { left: Vec<usize>, right: Vec<usize> },
}

impl Error {
    /// Whether the error describes the device or its driver rather than the
    /// tensor arguments.
    pub fn is_device_error(&self) -> bool {
        matches!(
            self,
            Self::VulkanUnavailable { .. }
                | Self::InvalidDeviceMode { .. }
                | Self::NoDevice { .. }
                | Self::DeviceIndexOutOfRange { .. }
                | Self::UnsupportedDevice { .. }
                | Self::Vulkan { .. }
                | Self::DeviceMismatch
        )
    }

    pub(crate) fn vulkan(operation: &'static str, result: ash::vk::Result) -> Self {
        Self::Vulkan {
            operation,
            code: result.as_raw(),
            name: format!("{result:?}"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VulkanUnavailable { reason } => {
                write!(formatter, "Vulkan is unavailable: {reason}")
            }
            Self::InvalidDeviceMode { value } => write!(
                formatter,
                "unknown Vulkan device mode {value:?}; expected \"physical\" or \"software\""
            ),
            Self::NoDevice { mode } => {
                write!(formatter, "no {mode} Vulkan compute device was found")
            }
            Self::DeviceIndexOutOfRange {
                index,
                available,
                mode,
            } => write!(
                formatter,
                "{mode} Vulkan device index {index} is out of range; {available} available"
            ),
            Self::UnsupportedDevice { name, reason } => {
                write!(formatter, "Vulkan device {name:?} is unsupported: {reason}")
            }
            Self::Vulkan {
                operation,
                code,
                name,
            } => write!(formatter, "{operation} failed with {name} ({code})"),
            Self::DeviceMismatch => write!(formatter, "tensors belong to different devices"),
            Self::EmptyTensor => write!(formatter, "a tensor must have at least one element"),
            Self::TensorTooLarge {
                elements,
                max_elements,
            } => write!(
                formatter,
                "a tensor with {elements} elements exceeds the device limit of {max_elements} elements"
            ),
            Self::ShapeMismatch { left, right } => {
                write!(formatter, "shapes {left:?} and {right:?} are incompatible")
            }
        }
    }
}

impl std::error::Error for Error {}

/// The result type used by NeuralRuby.
pub type Result<T, E = Error> = std::result::Result<T, E>;
