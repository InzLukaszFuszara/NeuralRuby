// SPDX-License-Identifier: GPL-3.0-only

use magnus::{
    Error as RubyError, RArray, RHash, RModule, Ruby, Symbol, TryConvert, Value, function, method,
    prelude::*,
    scan_args::{get_kwargs, scan_args},
};
use neuralruby::{Device, DeviceMode, Error, Tensor};

#[magnus::wrap(class = "NeuralRuby::Device", free_immediately, size)]
struct RubyDevice(Device);

impl RubyDevice {
    /// `NeuralRuby::Device.vulkan(index: 0, mode: nil)`
    fn vulkan(ruby: &Ruby, args: &[Value]) -> Result<Self, RubyError> {
        let args = scan_args::<(), (), (), (), RHash, ()>(args)?;
        let keywords = get_kwargs::<_, (), (Option<i64>, Option<Symbol>), ()>(
            args.keywords,
            &[],
            &["index", "mode"],
        )?;
        let (index, mode) = keywords.optional;
        let index = usize::try_from(index.unwrap_or_default()).map_err(|_| {
            RubyError::new(ruby.exception_arg_error(), "index must be non-negative")
        })?;
        let mode = match mode {
            None => DeviceMode::from_env(),
            Some(mode) => mode.name()?.parse(),
        }
        .map_err(|error| map_error(ruby, error))?;

        Device::vulkan_with_mode(index, mode)
            .map(Self)
            .map_err(|error| map_error(ruby, error))
    }

    fn index(&self) -> usize {
        self.0.index()
    }

    fn name(&self) -> String {
        self.0.info().name.clone()
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(rb_self.0.info().kind.as_str())
    }

    fn mode(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(rb_self.0.info().mode.as_str())
    }

    fn info(ruby: &Ruby, rb_self: &Self) -> Result<RHash, RubyError> {
        let info = rb_self.0.info();
        let hash = ruby.hash_new();
        hash.aset(ruby.to_symbol("index"), info.index)?;
        hash.aset(ruby.to_symbol("mode"), ruby.to_symbol(info.mode.as_str()))?;
        hash.aset(ruby.to_symbol("name"), info.name.as_str())?;
        hash.aset(ruby.to_symbol("kind"), ruby.to_symbol(info.kind.as_str()))?;
        hash.aset(ruby.to_symbol("vendor_id"), info.vendor_id)?;
        hash.aset(ruby.to_symbol("device_id"), info.device_id)?;
        hash.aset(ruby.to_symbol("api_version"), info.api_version.as_str())?;
        hash.aset(ruby.to_symbol("driver_version"), info.driver_version)?;
        hash.aset(ruby.to_symbol("driver_name"), info.driver_name.as_str())?;
        hash.aset(ruby.to_symbol("driver_info"), info.driver_info.as_str())?;
        hash.aset(ruby.to_symbol("workgroup_size"), info.workgroup_size)?;
        hash.aset(
            ruby.to_symbol("max_tensor_elements"),
            info.max_tensor_elements,
        )?;
        hash.aset(ruby.to_symbol("gpu_timestamps"), info.gpu_timestamps)?;
        Ok(hash)
    }

    fn stats(ruby: &Ruby, rb_self: &Self) -> Result<RHash, RubyError> {
        let stats = rb_self.0.stats();
        let hash = ruby.hash_new();
        hash.aset(ruby.to_symbol("dispatches"), stats.dispatches)?;
        hash.aset(ruby.to_symbol("uploads"), stats.uploads)?;
        hash.aset(ruby.to_symbol("readbacks"), stats.readbacks)?;
        Ok(hash)
    }

    fn eq(&self, other: Value) -> bool {
        <&RubyDevice>::try_convert(other).is_ok_and(|other| self.0.same_device(&other.0))
    }

    fn inspect(&self) -> String {
        let info = self.0.info();
        format!(
            "#<NeuralRuby::Device index={} mode={} kind={} name={:?}>",
            info.index,
            info.mode,
            info.kind.as_str(),
            info.name
        )
    }
}

#[magnus::wrap(class = "NeuralRuby::Tensor", free_immediately, size)]
struct RubyTensor(Tensor);

impl RubyTensor {
    /// `NeuralRuby.tensor(values, dtype: :f32, device:)`
    fn create(ruby: &Ruby, args: &[Value]) -> Result<Self, RubyError> {
        let args = scan_args::<(RArray,), (), (), (), RHash, ()>(args)?;
        let keywords = get_kwargs::<_, (&RubyDevice,), (Option<Symbol>,), ()>(
            args.keywords,
            &["device"],
            &["dtype"],
        )?;
        let (device,) = keywords.required;
        let (dtype,) = keywords.optional;
        if let Some(dtype) = dtype {
            let name = dtype.name()?;
            if name != "f32" {
                return Err(RubyError::new(
                    ruby.exception_arg_error(),
                    format!("unsupported dtype :{name}; NeuralRuby 0.0.1 supports :f32"),
                ));
            }
        }
        let (values,) = args.required;
        let data = values
            .into_iter()
            .map(|value| {
                if value.is_kind_of(ruby.class_array()) {
                    return Err(RubyError::new(
                        ruby.exception_arg_error(),
                        "NeuralRuby 0.0.1 supports one-dimensional tensors only",
                    ));
                }
                f64::try_convert(value).map(|value| value as f32)
            })
            .collect::<Result<Vec<f32>, _>>()?;

        Tensor::from_slice(&device.0, &data)
            .map(Self)
            .map_err(|error| map_error(ruby, error))
    }

    fn device(&self) -> RubyDevice {
        RubyDevice(self.0.device().clone())
    }

    fn shape(&self) -> Vec<usize> {
        self.0.shape().to_vec()
    }

    fn numel(&self) -> usize {
        self.0.numel()
    }

    fn dtype(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(rb_self.0.dtype().as_str())
    }

    fn add(ruby: &Ruby, rb_self: &Self, other: &RubyTensor) -> Result<Self, RubyError> {
        rb_self
            .0
            .add(&other.0)
            .map(Self)
            .map_err(|error| map_error(ruby, error))
    }

    fn to_a(ruby: &Ruby, rb_self: &Self) -> Result<Vec<f64>, RubyError> {
        rb_self
            .0
            .to_vec()
            .map(|values| values.into_iter().map(f64::from).collect())
            .map_err(|error| map_error(ruby, error))
    }

    fn inspect(&self) -> String {
        format!(
            "#<NeuralRuby::Tensor shape={:?} dtype={} device={}>",
            self.0.shape(),
            self.0.dtype(),
            self.0.device().index()
        )
    }
}

/// Selects the Ruby exception class for a core error.
fn error_class_name(error: &Error) -> &'static str {
    match error {
        Error::EmptyTensor | Error::TensorTooLarge { .. } | Error::ShapeMismatch { .. } => {
            "ShapeError"
        }
        error if error.is_device_error() => "DeviceError",
        _ => "Error",
    }
}

fn map_error(ruby: &Ruby, error: Error) -> RubyError {
    let class = ruby
        .class_object()
        .const_get::<_, RModule>("NeuralRuby")
        .and_then(|module| module.const_get(error_class_name(&error)));

    match class {
        Ok(class) => RubyError::new(class, error.to_string()),
        Err(error) => error,
    }
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), RubyError> {
    let module = ruby.define_module("NeuralRuby")?;
    let error = module.define_error("Error", ruby.exception_standard_error())?;
    module.define_error("DeviceError", error)?;
    module.define_error("ShapeError", error)?;

    let device = module.define_class("Device", ruby.class_object())?;
    device.undef_default_alloc_func();
    device.define_singleton_method("vulkan", function!(RubyDevice::vulkan, -1))?;
    device.define_method("index", method!(RubyDevice::index, 0))?;
    device.define_method("name", method!(RubyDevice::name, 0))?;
    device.define_method("kind", method!(RubyDevice::kind, 0))?;
    device.define_method("mode", method!(RubyDevice::mode, 0))?;
    device.define_method("info", method!(RubyDevice::info, 0))?;
    device.define_method("stats", method!(RubyDevice::stats, 0))?;
    device.define_method("==", method!(RubyDevice::eq, 1))?;
    device.define_method("inspect", method!(RubyDevice::inspect, 0))?;

    module.define_module_function("tensor", function!(RubyTensor::create, -1))?;
    let tensor = module.define_class("Tensor", ruby.class_object())?;
    tensor.undef_default_alloc_func();
    tensor.define_method("device", method!(RubyTensor::device, 0))?;
    tensor.define_method("shape", method!(RubyTensor::shape, 0))?;
    tensor.define_method("numel", method!(RubyTensor::numel, 0))?;
    tensor.define_method("dtype", method!(RubyTensor::dtype, 0))?;
    tensor.define_method("add", method!(RubyTensor::add, 1))?;
    tensor.define_method("+", method!(RubyTensor::add, 1))?;
    tensor.define_method("to_a", method!(RubyTensor::to_a, 0))?;
    tensor.define_method("inspect", method!(RubyTensor::inspect, 0))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::error_class_name;
    use magnus::{
        Value,
        error::{ErrorType, Tag},
        function,
    };
    use neuralruby::{DeviceMode, Error};

    fn panic_from_rust() -> bool {
        panic!("native callback test panic")
    }

    #[test]
    fn magnus_catches_a_panic_at_the_ruby_callback_boundary() {
        // This is the only test that initializes MRI in this process.
        let ruby = unsafe { magnus::embed::init() };
        ruby.define_global_function("neuralruby_test_panic", function!(panic_from_rust, 0))
            .unwrap();

        let error = ruby.eval::<Value>("neuralruby_test_panic").unwrap_err();

        assert!(matches!(error.error_type(), ErrorType::Jump(Tag::Fatal)));
    }

    #[test]
    fn core_errors_map_to_ruby_exception_classes() {
        let no_device = Error::NoDevice {
            mode: DeviceMode::Physical,
        };
        let mismatch = Error::ShapeMismatch {
            left: vec![2],
            right: vec![3],
        };

        assert_eq!(error_class_name(&no_device), "DeviceError");
        assert_eq!(error_class_name(&Error::DeviceMismatch), "DeviceError");
        assert_eq!(error_class_name(&Error::EmptyTensor), "ShapeError");
        assert_eq!(error_class_name(&mismatch), "ShapeError");
    }
}
