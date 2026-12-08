// SPDX-License-Identifier: GPL-3.0-only

use std::{
    collections::HashMap,
    fmt,
    str::FromStr,
    sync::{
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

use ash::vk;

use crate::{Error, Result, vulkan::Context};

/// Which Vulkan devices [`Device::vulkan`] may select.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DeviceMode {
    /// Discrete or integrated GPUs. This is the user profile.
    #[default]
    Physical,
    /// CPU implementations of Vulkan, such as Mesa Lavapipe. Used by tests.
    Software,
}

impl DeviceMode {
    /// The environment variable read by [`DeviceMode::from_env`].
    pub const ENV: &'static str = "NEURALRUBY_VULKAN_MODE";

    /// Reads `NEURALRUBY_VULKAN_MODE`; an unset variable selects [`DeviceMode::Physical`].
    pub fn from_env() -> Result<Self> {
        match std::env::var(Self::ENV) {
            Ok(value) => value.parse(),
            Err(std::env::VarError::NotPresent) => Ok(Self::Physical),
            Err(std::env::VarError::NotUnicode(value)) => Err(Error::InvalidDeviceMode {
                value: value.to_string_lossy().into_owned(),
            }),
        }
    }

    /// Whether a device of this kind may be selected in this mode.
    pub fn accepts(self, kind: DeviceKind) -> bool {
        match self {
            Self::Physical => matches!(kind, DeviceKind::DiscreteGpu | DeviceKind::IntegratedGpu),
            Self::Software => kind == DeviceKind::Cpu,
        }
    }

    /// The lowercase name used by the environment variable.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Physical => "physical",
            Self::Software => "software",
        }
    }
}

impl FromStr for DeviceMode {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "physical" => Ok(Self::Physical),
            "software" => Ok(Self::Software),
            _ => Err(Error::InvalidDeviceMode {
                value: value.to_owned(),
            }),
        }
    }
}

impl fmt::Display for DeviceMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The Vulkan device type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    DiscreteGpu,
    IntegratedGpu,
    VirtualGpu,
    Cpu,
    #[default]
    Other,
}

impl DeviceKind {
    /// The snake_case name used by the Ruby API.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DiscreteGpu => "discrete_gpu",
            Self::IntegratedGpu => "integrated_gpu",
            Self::VirtualGpu => "virtual_gpu",
            Self::Cpu => "cpu",
            Self::Other => "other",
        }
    }
}

impl From<vk::PhysicalDeviceType> for DeviceKind {
    fn from(kind: vk::PhysicalDeviceType) -> Self {
        match kind {
            vk::PhysicalDeviceType::DISCRETE_GPU => Self::DiscreteGpu,
            vk::PhysicalDeviceType::INTEGRATED_GPU => Self::IntegratedGpu,
            vk::PhysicalDeviceType::VIRTUAL_GPU => Self::VirtualGpu,
            vk::PhysicalDeviceType::CPU => Self::Cpu,
            _ => Self::Other,
        }
    }
}

/// Properties of an opened device, recorded in benchmark reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeviceInfo {
    /// Index among the devices allowed by `mode`, in Vulkan enumeration order.
    pub index: usize,
    pub mode: DeviceMode,
    pub name: String,
    pub kind: DeviceKind,
    pub vendor_id: u32,
    pub device_id: u32,
    /// For example `Vulkan 1.3.280`.
    pub api_version: String,
    /// Vendor-specific encoding of the driver version.
    pub driver_version: u32,
    pub driver_name: String,
    pub driver_info: String,
    /// Width of the compute workgroups dispatched by NeuralRuby.
    pub workgroup_size: u32,
    /// Largest number of `f32` elements in one tensor.
    pub max_tensor_elements: usize,
    /// Whether the compute queue reports GPU timestamps.
    pub gpu_timestamps: bool,
}

/// Counters of the work submitted to a device, used as an execution trace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeviceStats {
    /// Compute dispatches that completed.
    pub dispatches: u64,
    /// Host-to-device transfers that completed.
    pub uploads: u64,
    /// Device-to-host transfers that completed.
    pub readbacks: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Counters {
    pub(crate) dispatches: AtomicU64,
    pub(crate) uploads: AtomicU64,
    pub(crate) readbacks: AtomicU64,
}

impl Counters {
    pub(crate) fn record(counter: &AtomicU64) {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Debug)]
pub(crate) struct DeviceState {
    pub(crate) context: Context,
    pub(crate) counters: Counters,
}

/// A cloneable handle to a Vulkan compute device.
///
/// Opening the same mode and index again while a handle is alive returns the
/// same device, so tensors created through either handle can be combined.
#[derive(Clone, Debug)]
pub struct Device {
    pub(crate) state: Arc<DeviceState>,
}

type Registry = Mutex<HashMap<(DeviceMode, usize), Weak<DeviceState>>>;

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(Registry::default)
}

impl Device {
    /// Opens the Vulkan device at `index` among those allowed by
    /// [`DeviceMode::from_env`].
    pub fn vulkan(index: usize) -> Result<Self> {
        Self::vulkan_with_mode(index, DeviceMode::from_env()?)
    }

    /// Opens the Vulkan device at `index` among those allowed by `mode`.
    pub fn vulkan_with_mode(index: usize, mode: DeviceMode) -> Result<Self> {
        let mut devices = registry()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        devices.retain(|_, device| device.strong_count() > 0);
        if let Some(state) = devices.get(&(mode, index)).and_then(Weak::upgrade) {
            return Ok(Self { state });
        }
        let state = Arc::new(DeviceState {
            context: Context::open(mode, index)?,
            counters: Counters::default(),
        });
        devices.insert((mode, index), Arc::downgrade(&state));
        Ok(Self { state })
    }

    /// The index used to open this device.
    pub fn index(&self) -> usize {
        self.info().index
    }

    /// Properties of the selected device.
    pub fn info(&self) -> &DeviceInfo {
        &self.state.context.info
    }

    /// Work completed on this device since it was opened.
    pub fn stats(&self) -> DeviceStats {
        let counters = &self.state.counters;
        DeviceStats {
            dispatches: counters.dispatches.load(Ordering::Relaxed),
            uploads: counters.uploads.load(Ordering::Relaxed),
            readbacks: counters.readbacks.load(Ordering::Relaxed),
        }
    }

    /// Whether both handles refer to the same opened device.
    pub fn same_device(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.state, &other.state)
    }
}

impl PartialEq for Device {
    fn eq(&self, other: &Self) -> bool {
        self.same_device(other)
    }
}

impl Eq for Device {}

/// Returns the position in `kinds` of the `index`-th device allowed by `mode`.
pub(crate) fn select_device(kinds: &[DeviceKind], mode: DeviceMode, index: usize) -> Result<usize> {
    let eligible: Vec<_> = kinds
        .iter()
        .enumerate()
        .filter(|&(_, &kind)| mode.accepts(kind))
        .map(|(position, _)| position)
        .collect();
    if eligible.is_empty() {
        return Err(Error::NoDevice { mode });
    }
    eligible
        .get(index)
        .copied()
        .ok_or(Error::DeviceIndexOutOfRange {
            index,
            available: eligible.len(),
            mode,
        })
}

#[cfg(test)]
mod tests {
    use super::{DeviceKind, DeviceMode, select_device};
    use crate::Error;

    #[test]
    fn physical_mode_skips_software_devices() {
        let kinds = [
            DeviceKind::Cpu,
            DeviceKind::IntegratedGpu,
            DeviceKind::DiscreteGpu,
        ];

        assert_eq!(select_device(&kinds, DeviceMode::Physical, 0), Ok(1));
        assert_eq!(select_device(&kinds, DeviceMode::Physical, 1), Ok(2));
        assert_eq!(select_device(&kinds, DeviceMode::Software, 0), Ok(0));
    }

    #[test]
    fn empty_discovery_is_a_device_error() {
        let error = select_device(&[DeviceKind::Cpu], DeviceMode::Physical, 0).unwrap_err();

        assert_eq!(
            error,
            Error::NoDevice {
                mode: DeviceMode::Physical
            }
        );
        assert!(error.is_device_error());
        assert_eq!(
            error.to_string(),
            "no physical Vulkan compute device was found"
        );
        assert_eq!(
            select_device(&[], DeviceMode::Software, 0),
            Err(Error::NoDevice {
                mode: DeviceMode::Software
            })
        );
    }

    #[test]
    fn index_is_checked_against_eligible_devices() {
        let error = select_device(
            &[DeviceKind::DiscreteGpu, DeviceKind::Cpu],
            DeviceMode::Physical,
            1,
        )
        .unwrap_err();

        assert_eq!(
            error,
            Error::DeviceIndexOutOfRange {
                index: 1,
                available: 1,
                mode: DeviceMode::Physical
            }
        );
    }

    #[test]
    fn modes_parse_from_their_names() {
        assert_eq!("software".parse(), Ok(DeviceMode::Software));
        assert_eq!("physical".parse(), Ok(DeviceMode::Physical));
        assert_eq!(
            "gpu".parse::<DeviceMode>(),
            Err(Error::InvalidDeviceMode {
                value: "gpu".into()
            })
        );
    }
}
