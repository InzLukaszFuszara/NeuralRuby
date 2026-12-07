// SPDX-License-Identifier: GPL-3.0-only

use magnus::{
    Error as RubyError, RHash, RModule, Ruby, Value, function, method,
    prelude::*,
    scan_args::{get_kwargs, scan_args},
};
use neuralruby::{Device, Error, Tensor};

#[magnus::wrap(class = "NeuralRuby::Device", free_immediately)]
struct RubyDevice(Device);

impl RubyDevice {
    fn vulkan(ruby: &Ruby, args: &[Value]) -> Result<Self, RubyError> {
        let args = scan_args::<(), (), (), (), RHash, ()>(args)?;
        let keywords = get_kwargs::<_, (), (Option<i64>,), ()>(args.keywords, &[], &["index"])?;
        let (index,) = keywords.optional;
        let index = usize::try_from(index.unwrap_or_default()).map_err(|_| {
            RubyError::new(ruby.exception_arg_error(), "index must be non-negative")
        })?;

        Device::vulkan(index)
            .map(Self)
            .map_err(|error| map_error(ruby, error))
    }

    fn index(&self) -> usize {
        self.0.index()
    }
}

#[magnus::wrap(class = "NeuralRuby::Tensor", free_immediately)]
struct RubyTensor(Tensor);

impl RubyTensor {
    fn device(&self) -> RubyDevice {
        RubyDevice(self.0.device().clone())
    }
}

fn map_error(ruby: &Ruby, error: Error) -> RubyError {
    let class_name = match error {
        Error::VulkanUnavailable { .. } => "DeviceError",
        _ => "Error",
    };
    let class = ruby
        .class_object()
        .const_get::<_, RModule>("NeuralRuby")
        .and_then(|module| module.const_get(class_name));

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

    let device = module.define_class("Device", ruby.class_object())?;
    device.undef_default_alloc_func();
    device.define_singleton_method("vulkan", function!(RubyDevice::vulkan, -1))?;
    device.define_method("index", method!(RubyDevice::index, 0))?;

    let tensor = module.define_class("Tensor", ruby.class_object())?;
    tensor.undef_default_alloc_func();
    tensor.define_method("device", method!(RubyTensor::device, 0))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use magnus::{
        Value,
        error::{ErrorType, Tag},
        function,
    };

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
}
