// SPDX-License-Identifier: GPL-3.0-only

//! Rust API of NeuralRuby: tensors computed on GPUs through Vulkan Compute.
//!
//! ```no_run
//! use neuralruby::{Device, Tensor};
//!
//! # fn main() -> neuralruby::Result<()> {
//! let gpu = Device::vulkan(0)?;
//! let a = Tensor::from_slice(&gpu, &[1.0, 2.0])?;
//! let b = Tensor::from_slice(&gpu, &[3.0, 4.0])?;
//! assert_eq!(a.add(&b)?.to_vec()?, [4.0, 6.0]);
//! # Ok(())
//! # }
//! ```
//!
//! [`Device::vulkan`] reads `NEURALRUBY_VULKAN_MODE`. The default `physical`
//! mode accepts discrete and integrated GPUs; `software` accepts CPU Vulkan
//! implementations such as Mesa Lavapipe for tests.

mod device;
mod error;
mod tensor;
mod vulkan;

pub use device::{Device, DeviceInfo, DeviceKind, DeviceMode, DeviceStats};
pub use error::{Error, Result};
pub use tensor::{DType, Tensor};
