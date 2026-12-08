// SPDX-License-Identifier: GPL-3.0-only

//! Vulkan objects owned by one opened device.
//!
//! Every public operation records one command buffer, submits it to the
//! compute queue and waits for its fence before returning. Each command buffer
//! ends with a pipeline barrier that makes its writes available to the next
//! compute or transfer command on the same queue.

use std::{
    ffi::{CStr, c_char},
    io::Cursor,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use ash::vk;

use crate::{DeviceInfo, DeviceKind, DeviceMode, Error, Result, device::select_device};

const ADD_F32_SPV: &[u8] = include_bytes!("../shaders/add_f32.spv");
const PREFERRED_WORKGROUP_SIZE: u32 = 256;
/// The minimum `maxComputeWorkGroupCount[0]` every Vulkan device supports.
const MAX_DISPATCH_WORKGROUPS: u32 = 65_535;
const F32_SIZE: u64 = std::mem::size_of::<f32>() as u64;

/// A buffer and the memory bound to it.
#[derive(Debug)]
pub(crate) struct Allocation {
    pub(crate) buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
    coherent: bool,
}

struct Submission {
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    command_buffer: vk::CommandBuffer,
    fence: vk::Fence,
    descriptor_pool: vk::DescriptorPool,
    query_pool: vk::QueryPool,
}

/// The Vulkan instance, logical device and compute pipeline of a [`Device`](crate::Device).
pub(crate) struct Context {
    _entry: ash::Entry,
    instance: ash::Instance,
    device: Option<ash::Device>,
    memory: vk::PhysicalDeviceMemoryProperties,
    set_layout: vk::DescriptorSetLayout,
    pipeline_layout: vk::PipelineLayout,
    add_pipeline: vk::Pipeline,
    submission: Mutex<Submission>,
    timestamp_mask: u64,
    timestamp_period: f32,
    max_workgroups: u32,
    pub(crate) info: DeviceInfo,
}

impl std::fmt::Debug for Context {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Context")
            .field("info", &self.info)
            .finish_non_exhaustive()
    }
}

impl Context {
    /// Loads Vulkan, selects a device allowed by `mode` and builds the compute pipeline.
    pub(crate) fn open(mode: DeviceMode, index: usize) -> Result<Self> {
        // SAFETY: loading the system Vulkan loader runs its initialization code.
        // The entry is kept alive for as long as any object created from it.
        let entry = unsafe { ash::Entry::load() }.map_err(|error| Error::VulkanUnavailable {
            reason: format!("the Vulkan loader could not be loaded: {error}"),
        })?;

        // SAFETY: the entry was loaded successfully.
        let loader_version = unsafe { entry.try_enumerate_instance_version() }
            .map_err(|result| Error::vulkan("vkEnumerateInstanceVersion", result))?
            .unwrap_or(vk::API_VERSION_1_0);
        if loader_version < vk::API_VERSION_1_2 {
            return Err(Error::VulkanUnavailable {
                reason: format!(
                    "the Vulkan loader supports {}; Vulkan 1.2 is required",
                    format_version(loader_version)
                ),
            });
        }

        let application = vk::ApplicationInfo::default()
            .application_name(c"NeuralRuby")
            .engine_name(c"NeuralRuby")
            .engine_version(vk::make_api_version(0, 0, 0, 1))
            .api_version(vk::API_VERSION_1_2);
        let instance_info = vk::InstanceCreateInfo::default().application_info(&application);
        // SAFETY: the create info and the application info outlive the call.
        let instance = match unsafe { entry.create_instance(&instance_info, None) } {
            Ok(instance) => instance,
            Err(vk::Result::ERROR_INCOMPATIBLE_DRIVER) => return Err(Error::NoDevice { mode }),
            Err(result) => return Err(Error::vulkan("vkCreateInstance", result)),
        };

        let mut context = Self {
            _entry: entry,
            instance,
            device: None,
            memory: vk::PhysicalDeviceMemoryProperties::default(),
            set_layout: vk::DescriptorSetLayout::null(),
            pipeline_layout: vk::PipelineLayout::null(),
            add_pipeline: vk::Pipeline::null(),
            submission: Mutex::new(Submission {
                queue: vk::Queue::null(),
                command_pool: vk::CommandPool::null(),
                command_buffer: vk::CommandBuffer::null(),
                fence: vk::Fence::null(),
                descriptor_pool: vk::DescriptorPool::null(),
                query_pool: vk::QueryPool::null(),
            }),
            timestamp_mask: 0,
            timestamp_period: 0.0,
            max_workgroups: 1,
            info: DeviceInfo::default(),
        };
        // On error `context` is dropped and destroys whatever was created so far.
        context.initialize(mode, index)?;
        Ok(context)
    }

    fn initialize(&mut self, mode: DeviceMode, index: usize) -> Result<()> {
        // SAFETY: the instance is valid until `Context` is dropped.
        let physical_devices = unsafe { self.instance.enumerate_physical_devices() }
            .map_err(|result| Error::vulkan("vkEnumeratePhysicalDevices", result))?;
        let properties: Vec<_> = physical_devices
            .iter()
            // SAFETY: every handle comes from the enumeration above.
            .map(|&device| unsafe { self.instance.get_physical_device_properties(device) })
            .collect();
        let kinds: Vec<_> = properties
            .iter()
            .map(|properties| DeviceKind::from(properties.device_type))
            .collect();
        let position = select_device(&kinds, mode, index)?;
        let physical = physical_devices[position];
        let properties = properties[position];
        let name = c_string(&properties.device_name);

        let unsupported = |reason: String| Error::UnsupportedDevice {
            name: name.clone(),
            reason,
        };
        if properties.api_version < vk::API_VERSION_1_2 {
            return Err(unsupported(format!(
                "it supports {}; Vulkan 1.2 is required",
                format_version(properties.api_version)
            )));
        }

        // SAFETY: `physical` is a valid handle of this instance.
        let families = unsafe {
            self.instance
                .get_physical_device_queue_family_properties(physical)
        };
        let (family_index, family) = families
            .iter()
            .enumerate()
            .filter(|(_, family)| family.queue_flags.contains(vk::QueueFlags::COMPUTE))
            // Prefer a dedicated compute family, then any family with compute.
            .min_by_key(|(_, family)| family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .ok_or_else(|| unsupported("it has no compute queue".into()))?;
        let family_index = u32::try_from(family_index).expect("Vulkan family indices are u32");

        let mut maintenance3 = vk::PhysicalDeviceMaintenance3Properties::default();
        let mut driver = vk::PhysicalDeviceDriverProperties::default();
        let mut properties2 = vk::PhysicalDeviceProperties2::default()
            .push_next(&mut maintenance3)
            .push_next(&mut driver);
        // SAFETY: Vulkan 1.1 core query on a Vulkan 1.2 device; the chain outlives the call.
        unsafe {
            self.instance
                .get_physical_device_properties2(physical, &mut properties2)
        };
        // SAFETY: `physical` is a valid handle of this instance.
        self.memory = unsafe {
            self.instance
                .get_physical_device_memory_properties(physical)
        };

        let limits = properties.limits;
        let workgroup_size = PREFERRED_WORKGROUP_SIZE
            .min(limits.max_compute_work_group_size[0])
            .min(limits.max_compute_work_group_invocations)
            .max(1);
        let max_bytes =
            u64::from(limits.max_storage_buffer_range).min(maintenance3.max_memory_allocation_size);
        let (max_workgroups, max_elements) = dispatch_limits(
            workgroup_size,
            limits.max_compute_work_group_count[0],
            max_bytes,
        );
        self.max_workgroups = max_workgroups;

        if family.timestamp_valid_bits > 0 && limits.timestamp_period > 0.0 {
            self.timestamp_mask = if family.timestamp_valid_bits >= 64 {
                u64::MAX
            } else {
                (1u64 << family.timestamp_valid_bits) - 1
            };
            self.timestamp_period = limits.timestamp_period;
        }

        self.info = DeviceInfo {
            index,
            mode,
            name: name.clone(),
            kind: kinds[position],
            vendor_id: properties.vendor_id,
            device_id: properties.device_id,
            api_version: format_version(properties.api_version),
            driver_version: properties.driver_version,
            driver_name: c_string(&driver.driver_name),
            driver_info: c_string(&driver.driver_info),
            workgroup_size,
            max_tensor_elements: usize::try_from(max_elements).unwrap_or(usize::MAX),
            gpu_timestamps: self.timestamp_mask != 0,
        };

        let priorities = [1.0];
        let queue_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family_index)
            .queue_priorities(&priorities)];
        let device_info = vk::DeviceCreateInfo::default().queue_create_infos(&queue_info);
        // SAFETY: the create infos outlive the call; the family supports compute.
        let device = unsafe { self.instance.create_device(physical, &device_info, None) }
            .map_err(|result| Error::vulkan("vkCreateDevice", result))?;
        let device = self.device.insert(device);
        let submission = self
            .submission
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // SAFETY: one queue was requested from `family_index`.
        submission.queue = unsafe { device.get_device_queue(family_index, 0) };

        let bindings: Vec<_> = (0..3)
            .map(|binding| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(binding)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE)
            })
            .collect();
        let layout_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        // SAFETY: valid device and create info.
        self.set_layout = unsafe { device.create_descriptor_set_layout(&layout_info, None) }
            .map_err(|result| Error::vulkan("vkCreateDescriptorSetLayout", result))?;

        let set_layouts = [self.set_layout];
        let push_constants = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::COMPUTE)
            .offset(0)
            .size(4)];
        let pipeline_layout_info = vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&set_layouts)
            .push_constant_ranges(&push_constants);
        // SAFETY: valid device and create info.
        self.pipeline_layout =
            unsafe { device.create_pipeline_layout(&pipeline_layout_info, None) }
                .map_err(|result| Error::vulkan("vkCreatePipelineLayout", result))?;

        let code = ash::util::read_spv(&mut Cursor::new(ADD_F32_SPV))
            .expect("the embedded SPIR-V is word aligned");
        let module_info = vk::ShaderModuleCreateInfo::default().code(&code);
        // SAFETY: the embedded SPIR-V is compiled for Vulkan 1.2.
        let module = unsafe { device.create_shader_module(&module_info, None) }
            .map_err(|result| Error::vulkan("vkCreateShaderModule", result))?;
        let workgroup_bytes = workgroup_size.to_ne_bytes();
        let map_entries = [vk::SpecializationMapEntry::default()
            .constant_id(0)
            .offset(0)
            .size(4)];
        let specialization = vk::SpecializationInfo::default()
            .map_entries(&map_entries)
            .data(&workgroup_bytes);
        let stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::COMPUTE)
            .module(module)
            .name(c"main")
            .specialization_info(&specialization);
        let pipeline_info = [vk::ComputePipelineCreateInfo::default()
            .stage(stage)
            .layout(self.pipeline_layout)];
        // SAFETY: the module, layout and specialization data outlive the call.
        let pipelines = unsafe {
            device.create_compute_pipelines(vk::PipelineCache::null(), &pipeline_info, None)
        };
        // SAFETY: the module is no longer needed after pipeline creation.
        unsafe { device.destroy_shader_module(module, None) };
        self.add_pipeline =
            pipelines.map_err(|(_, result)| Error::vulkan("vkCreateComputePipelines", result))?[0];

        let pool_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
            .queue_family_index(family_index);
        // SAFETY: valid device and create info.
        submission.command_pool = unsafe { device.create_command_pool(&pool_info, None) }
            .map_err(|result| Error::vulkan("vkCreateCommandPool", result))?;
        let allocate_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(submission.command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        // SAFETY: the pool belongs to `device`.
        submission.command_buffer = unsafe { device.allocate_command_buffers(&allocate_info) }
            .map_err(|result| Error::vulkan("vkAllocateCommandBuffers", result))?[0];
        // SAFETY: valid device and create info.
        submission.fence = unsafe { device.create_fence(&vk::FenceCreateInfo::default(), None) }
            .map_err(|result| Error::vulkan("vkCreateFence", result))?;

        let pool_sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(3)];
        let descriptor_pool_info = vk::DescriptorPoolCreateInfo::default()
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
            .max_sets(1)
            .pool_sizes(&pool_sizes);
        // SAFETY: valid device and create info.
        submission.descriptor_pool =
            unsafe { device.create_descriptor_pool(&descriptor_pool_info, None) }
                .map_err(|result| Error::vulkan("vkCreateDescriptorPool", result))?;

        if self.timestamp_mask != 0 {
            let query_info = vk::QueryPoolCreateInfo::default()
                .query_type(vk::QueryType::TIMESTAMP)
                .query_count(2);
            // SAFETY: valid device and create info.
            submission.query_pool = unsafe { device.create_query_pool(&query_info, None) }
                .map_err(|result| Error::vulkan("vkCreateQueryPool", result))?;
        }
        Ok(())
    }

    fn device(&self) -> &ash::Device {
        self.device
            .as_ref()
            .expect("an opened context has a logical device")
    }

    fn lock(&self) -> MutexGuard<'_, Submission> {
        // Submissions leave no partial state behind, so a poisoned lock is usable.
        self.submission
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Creates a buffer of `size` bytes in memory with the `required` properties.
    pub(crate) fn allocate(
        &self,
        size: u64,
        usage: vk::BufferUsageFlags,
        required: vk::MemoryPropertyFlags,
        preferred: vk::MemoryPropertyFlags,
    ) -> Result<Allocation> {
        let device = self.device();
        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        // SAFETY: valid device and create info.
        let buffer = unsafe { device.create_buffer(&buffer_info, None) }
            .map_err(|result| Error::vulkan("vkCreateBuffer", result))?;
        // SAFETY: `buffer` was created above.
        let requirements = unsafe { device.get_buffer_memory_requirements(buffer) };
        let Some(type_index) = find_memory_type(
            &self.memory,
            requirements.memory_type_bits,
            required,
            preferred,
        ) else {
            // SAFETY: the buffer is unused.
            unsafe { device.destroy_buffer(buffer, None) };
            return Err(Error::UnsupportedDevice {
                name: self.info.name.clone(),
                reason: format!("it has no memory type with {required:?}"),
            });
        };
        let flags = self.memory.memory_types[type_index as usize].property_flags;
        let allocate_info = vk::MemoryAllocateInfo::default()
            .allocation_size(requirements.size)
            .memory_type_index(type_index);
        // SAFETY: the type index satisfies the buffer requirements.
        let memory = match unsafe { device.allocate_memory(&allocate_info, None) } {
            Ok(memory) => memory,
            Err(result) => {
                // SAFETY: the buffer is unused.
                unsafe { device.destroy_buffer(buffer, None) };
                return Err(Error::vulkan("vkAllocateMemory", result));
            }
        };
        // SAFETY: the memory is unbound and large enough for the buffer.
        if let Err(result) = unsafe { device.bind_buffer_memory(buffer, memory, 0) } {
            // SAFETY: both objects are unused.
            unsafe {
                device.destroy_buffer(buffer, None);
                device.free_memory(memory, None);
            }
            return Err(Error::vulkan("vkBindBufferMemory", result));
        }
        Ok(Allocation {
            buffer,
            memory,
            size,
            coherent: flags.contains(vk::MemoryPropertyFlags::HOST_COHERENT),
        })
    }

    /// Destroys a buffer that no pending command uses.
    pub(crate) fn release(&self, allocation: &Allocation) {
        let device = self.device();
        // SAFETY: operations wait for their fence, so no command uses the buffer.
        unsafe {
            device.destroy_buffer(allocation.buffer, None);
            device.free_memory(allocation.memory, None);
        }
    }

    /// Allocates a device-local storage buffer for `len` `f32` values.
    pub(crate) fn allocate_storage(&self, len: usize) -> Result<Allocation> {
        self.allocate(
            len as u64 * F32_SIZE,
            vk::BufferUsageFlags::STORAGE_BUFFER
                | vk::BufferUsageFlags::TRANSFER_SRC
                | vk::BufferUsageFlags::TRANSFER_DST,
            vk::MemoryPropertyFlags::empty(),
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
    }

    /// Copies `data` into `destination` through a host-visible transfer buffer.
    pub(crate) fn upload(&self, destination: &Allocation, data: &[f32]) -> Result<()> {
        let staging = Staging::new(
            self,
            self.allocate(
                destination.size,
                vk::BufferUsageFlags::TRANSFER_SRC,
                vk::MemoryPropertyFlags::HOST_VISIBLE,
                vk::MemoryPropertyFlags::HOST_COHERENT,
            )?,
        );
        let device = self.device();
        let bytes = as_bytes(data);
        // SAFETY: the memory is host visible, unmapped and at least `bytes.len()` long.
        unsafe {
            let pointer = device
                .map_memory(
                    staging.0.memory,
                    0,
                    vk::WHOLE_SIZE,
                    vk::MemoryMapFlags::empty(),
                )
                .map_err(|result| Error::vulkan("vkMapMemory", result))?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer.cast(), bytes.len());
            if !staging.0.coherent {
                let range = vk::MappedMemoryRange::default()
                    .memory(staging.0.memory)
                    .size(vk::WHOLE_SIZE);
                device
                    .flush_mapped_memory_ranges(&[range])
                    .map_err(|result| Error::vulkan("vkFlushMappedMemoryRanges", result))?;
            }
            device.unmap_memory(staging.0.memory);
        }

        self.submit(|device, commands| {
            let region = [vk::BufferCopy::default().size(destination.size)];
            // SAFETY: both buffers are valid and large enough.
            unsafe {
                device.cmd_copy_buffer(commands, staging.0.buffer, destination.buffer, &region);
            }
            barrier(
                device,
                commands,
                vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::COMPUTE_SHADER | vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_READ,
            );
        })
    }

    /// Waits for prior work and copies `len` values from `source` to the host.
    pub(crate) fn readback(&self, source: &Allocation, len: usize) -> Result<Vec<f32>> {
        let staging = Staging::new(
            self,
            self.allocate(
                source.size,
                vk::BufferUsageFlags::TRANSFER_DST,
                vk::MemoryPropertyFlags::HOST_VISIBLE,
                vk::MemoryPropertyFlags::HOST_CACHED | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?,
        );
        self.submit(|device, commands| {
            let region = [vk::BufferCopy::default().size(source.size)];
            // SAFETY: both buffers are valid and large enough.
            unsafe {
                device.cmd_copy_buffer(commands, source.buffer, staging.0.buffer, &region);
            }
            barrier(
                device,
                commands,
                vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::HOST,
                vk::AccessFlags::HOST_READ,
            );
        })?;

        let device = self.device();
        let mut values = vec![0.0f32; len];
        // SAFETY: the fence wait above completed the copy; the memory is host visible.
        unsafe {
            let pointer = device
                .map_memory(
                    staging.0.memory,
                    0,
                    vk::WHOLE_SIZE,
                    vk::MemoryMapFlags::empty(),
                )
                .map_err(|result| Error::vulkan("vkMapMemory", result))?;
            if !staging.0.coherent {
                let range = vk::MappedMemoryRange::default()
                    .memory(staging.0.memory)
                    .size(vk::WHOLE_SIZE);
                device
                    .invalidate_mapped_memory_ranges(&[range])
                    .map_err(|result| Error::vulkan("vkInvalidateMappedMemoryRanges", result))?;
            }
            std::ptr::copy_nonoverlapping(
                pointer.cast::<f32>().cast_const(),
                values.as_mut_ptr(),
                len,
            );
            device.unmap_memory(staging.0.memory);
        }
        Ok(values)
    }

    /// Dispatches `output[i] = lhs[i] + rhs[i]` for `len` values.
    ///
    /// Returns the GPU execution time when the queue supports timestamps.
    pub(crate) fn add(
        &self,
        lhs: &Allocation,
        rhs: &Allocation,
        output: &Allocation,
        len: usize,
    ) -> Result<Option<Duration>> {
        let len = u32::try_from(len).expect("tensor lengths are validated against u32");
        let workgroups = len
            .div_ceil(self.info.workgroup_size)
            .min(self.max_workgroups);
        let device = self.device();
        let mut guard = self.lock();
        let submission = &mut *guard;

        let set_layouts = [self.set_layout];
        let allocate_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(submission.descriptor_pool)
            .set_layouts(&set_layouts);
        // SAFETY: the pool has room for one set, which is freed below.
        let set = unsafe { device.allocate_descriptor_sets(&allocate_info) }
            .map_err(|result| Error::vulkan("vkAllocateDescriptorSets", result))?[0];
        let buffers = [lhs, rhs, output].map(|allocation| {
            [vk::DescriptorBufferInfo::default()
                .buffer(allocation.buffer)
                .range(vk::WHOLE_SIZE)]
        });
        let writes: Vec<_> = buffers
            .iter()
            .zip(0..)
            .map(|(info, binding)| {
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(binding)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(info)
            })
            .collect();
        // SAFETY: the set and buffers are valid.
        unsafe { device.update_descriptor_sets(&writes, &[]) };

        let query_pool = submission.query_pool;
        let result = self.submit_locked(submission, |device, commands| {
            // SAFETY: all handles are valid and the pipeline matches the layout.
            unsafe {
                if query_pool != vk::QueryPool::null() {
                    device.cmd_reset_query_pool(commands, query_pool, 0, 2);
                    device.cmd_write_timestamp(
                        commands,
                        vk::PipelineStageFlags::TOP_OF_PIPE,
                        query_pool,
                        0,
                    );
                }
                device.cmd_bind_pipeline(
                    commands,
                    vk::PipelineBindPoint::COMPUTE,
                    self.add_pipeline,
                );
                device.cmd_bind_descriptor_sets(
                    commands,
                    vk::PipelineBindPoint::COMPUTE,
                    self.pipeline_layout,
                    0,
                    &[set],
                    &[],
                );
                device.cmd_push_constants(
                    commands,
                    self.pipeline_layout,
                    vk::ShaderStageFlags::COMPUTE,
                    0,
                    &len.to_ne_bytes(),
                );
                device.cmd_dispatch(commands, workgroups, 1, 1);
                if query_pool != vk::QueryPool::null() {
                    device.cmd_write_timestamp(
                        commands,
                        vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                        query_pool,
                        1,
                    );
                }
            }
            barrier(
                device,
                commands,
                vk::PipelineStageFlags::COMPUTE_SHADER,
                vk::AccessFlags::SHADER_WRITE,
                vk::PipelineStageFlags::COMPUTE_SHADER | vk::PipelineStageFlags::TRANSFER,
                vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_READ,
            );
        });
        // SAFETY: the submission finished or failed, so the set is unused.
        unsafe {
            let _ = device.free_descriptor_sets(submission.descriptor_pool, &[set]);
        }
        result?;

        if query_pool == vk::QueryPool::null() {
            return Ok(None);
        }
        let mut stamps = [0u64; 2];
        // SAFETY: both queries were written by the completed submission.
        unsafe {
            device.get_query_pool_results(
                query_pool,
                0,
                &mut stamps,
                vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
            )
        }
        .map_err(|result| Error::vulkan("vkGetQueryPoolResults", result))?;
        let ticks = (stamps[1] & self.timestamp_mask).wrapping_sub(stamps[0] & self.timestamp_mask)
            & self.timestamp_mask;
        let nanos = ticks as f64 * f64::from(self.timestamp_period);
        Ok(Some(Duration::from_nanos(nanos.round() as u64)))
    }

    fn submit(&self, record: impl FnOnce(&ash::Device, vk::CommandBuffer)) -> Result<()> {
        self.submit_locked(&mut self.lock(), record)
    }

    fn submit_locked(
        &self,
        submission: &mut Submission,
        record: impl FnOnce(&ash::Device, vk::CommandBuffer),
    ) -> Result<()> {
        let device = self.device();
        let commands = submission.command_buffer;
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        // SAFETY: the previous submission has completed, so the buffer can be reset.
        unsafe {
            device
                .reset_command_buffer(commands, vk::CommandBufferResetFlags::empty())
                .map_err(|result| Error::vulkan("vkResetCommandBuffer", result))?;
            device
                .begin_command_buffer(commands, &begin)
                .map_err(|result| Error::vulkan("vkBeginCommandBuffer", result))?;
        }
        record(device, commands);
        let command_buffers = [commands];
        let submit = [vk::SubmitInfo::default().command_buffers(&command_buffers)];
        // SAFETY: the buffer is recorded, the fence is unsignaled and both belong to `device`.
        unsafe {
            device
                .end_command_buffer(commands)
                .map_err(|result| Error::vulkan("vkEndCommandBuffer", result))?;
            device
                .queue_submit(submission.queue, &submit, submission.fence)
                .map_err(|result| Error::vulkan("vkQueueSubmit", result))?;
            let waited = device.wait_for_fences(&[submission.fence], true, u64::MAX);
            device
                .reset_fences(&[submission.fence])
                .map_err(|result| Error::vulkan("vkResetFences", result))?;
            waited.map_err(|result| Error::vulkan("vkWaitForFences", result))?;
        }
        Ok(())
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        let submission = self
            .submission
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(device) = &self.device {
            // SAFETY: tensors keep the context alive, so nothing else uses these
            // objects; waiting for idle covers any work after a failed wait.
            unsafe {
                let _ = device.device_wait_idle();
                device.destroy_query_pool(submission.query_pool, None);
                device.destroy_descriptor_pool(submission.descriptor_pool, None);
                device.destroy_fence(submission.fence, None);
                device.destroy_command_pool(submission.command_pool, None);
                device.destroy_pipeline(self.add_pipeline, None);
                device.destroy_pipeline_layout(self.pipeline_layout, None);
                device.destroy_descriptor_set_layout(self.set_layout, None);
                device.destroy_device(None);
            }
        }
        // SAFETY: every child object was destroyed above.
        unsafe { self.instance.destroy_instance(None) };
    }
}

/// Releases a temporary transfer buffer on every return path.
struct Staging<'context>(Allocation, &'context Context);

impl<'context> Staging<'context> {
    fn new(context: &'context Context, allocation: Allocation) -> Self {
        Self(allocation, context)
    }
}

impl Drop for Staging<'_> {
    fn drop(&mut self) {
        self.1.release(&self.0);
    }
}

fn barrier(
    device: &ash::Device,
    commands: vk::CommandBuffer,
    source_stage: vk::PipelineStageFlags,
    source_access: vk::AccessFlags,
    destination_stage: vk::PipelineStageFlags,
    destination_access: vk::AccessFlags,
) {
    let memory = [vk::MemoryBarrier::default()
        .src_access_mask(source_access)
        .dst_access_mask(destination_access)];
    // SAFETY: the command buffer is in the recording state.
    unsafe {
        device.cmd_pipeline_barrier(
            commands,
            source_stage,
            destination_stage,
            vk::DependencyFlags::empty(),
            &memory,
            &[],
            &[],
        );
    }
}

/// Picks a memory type allowed by `type_bits`, preferring extra properties.
pub(crate) fn find_memory_type(
    memory: &vk::PhysicalDeviceMemoryProperties,
    type_bits: u32,
    required: vk::MemoryPropertyFlags,
    preferred: vk::MemoryPropertyFlags,
) -> Option<u32> {
    let types = &memory.memory_types[..memory.memory_type_count as usize];
    let find = |flags: vk::MemoryPropertyFlags| {
        (0..types.len()).find(|&index| {
            type_bits & (1 << index) != 0 && types[index].property_flags.contains(flags)
        })
    };
    find(required | preferred)
        .or_else(|| find(required))
        .map(|index| index as u32)
}

fn as_bytes(values: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and every byte pattern is a valid u8.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values)) }
}

fn c_string(chars: &[c_char]) -> String {
    CStr::from_bytes_until_nul(
        // SAFETY: c_char and u8 have the same size and alignment.
        unsafe { std::slice::from_raw_parts(chars.as_ptr().cast(), chars.len()) },
    )
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default()
}

/// Returns the workgroup count to dispatch at most and the largest tensor
/// length the grid-stride shader can address.
///
/// Drivers such as RADV report `maxComputeWorkGroupCount[0] = u32::MAX`, so
/// the count is capped at the Vulkan-guaranteed minimum of 65 535: the
/// grid-stride loop covers longer tensors, and the stride stays far below
/// `u32::MAX`. The shader indexes with u32 and must not overflow
/// `i += stride`, so lengths stop one stride short of `u32::MAX`.
fn dispatch_limits(workgroup_size: u32, max_workgroup_count: u32, max_bytes: u64) -> (u32, u64) {
    let max_workgroups = max_workgroup_count.clamp(1, MAX_DISPATCH_WORKGROUPS);
    let max_stride = u64::from(workgroup_size) * u64::from(max_workgroups);
    let max_elements = (max_bytes / F32_SIZE).min(u64::from(u32::MAX).saturating_sub(max_stride));
    (max_workgroups, max_elements)
}

fn format_version(version: u32) -> String {
    format!(
        "Vulkan {}.{}.{}",
        vk::api_version_major(version),
        vk::api_version_minor(version),
        vk::api_version_patch(version)
    )
}

#[cfg(test)]
mod tests {
    use super::{F32_SIZE, MAX_DISPATCH_WORKGROUPS, dispatch_limits, find_memory_type};
    use ash::vk;

    #[test]
    fn unbounded_workgroup_counts_are_capped() {
        // RADV reports u32::MAX workgroups; 256 * u32::MAX overflowed before.
        let (workgroups, elements) = dispatch_limits(256, u32::MAX, u64::from(u32::MAX) * 4);

        assert_eq!(workgroups, MAX_DISPATCH_WORKGROUPS);
        let stride = 256 * u64::from(MAX_DISPATCH_WORKGROUPS);
        assert_eq!(elements, u64::from(u32::MAX) - stride);
    }

    #[test]
    fn dispatch_limits_respect_small_devices() {
        let (workgroups, elements) = dispatch_limits(64, 0, 1024 * F32_SIZE);

        assert_eq!(workgroups, 1);
        assert_eq!(elements, 1024);
    }

    fn memory(flags: &[vk::MemoryPropertyFlags]) -> vk::PhysicalDeviceMemoryProperties {
        let mut memory = vk::PhysicalDeviceMemoryProperties {
            memory_type_count: flags.len() as u32,
            ..Default::default()
        };
        for (slot, &flags) in memory.memory_types.iter_mut().zip(flags) {
            slot.property_flags = flags;
        }
        memory
    }

    #[test]
    fn memory_selection_prefers_optional_properties() {
        use vk::MemoryPropertyFlags as F;
        let memory = memory(&[
            F::HOST_VISIBLE,
            F::HOST_VISIBLE | F::HOST_COHERENT,
            F::DEVICE_LOCAL,
        ]);

        assert_eq!(
            find_memory_type(&memory, 0b111, F::HOST_VISIBLE, F::HOST_COHERENT),
            Some(1)
        );
        assert_eq!(
            find_memory_type(&memory, 0b001, F::HOST_VISIBLE, F::HOST_COHERENT),
            Some(0)
        );
        assert_eq!(
            find_memory_type(&memory, 0b011, F::DEVICE_LOCAL, F::empty()),
            None
        );
    }

    #[test]
    fn embedded_shader_is_spirv() {
        let words = ash::util::read_spv(&mut std::io::Cursor::new(super::ADD_F32_SPV)).unwrap();

        assert_eq!(words[0], 0x0723_0203);
        assert_eq!(F32_SIZE, 4);
    }
}
