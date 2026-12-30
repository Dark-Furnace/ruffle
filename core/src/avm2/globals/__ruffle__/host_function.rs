//! `__ruffle__.HostFunction` native methods

use crate::avm2::activation::Activation;
use crate::avm2::error::Error;
use crate::avm2::function::FunctionArgs;
use crate::avm2::value::Value;
use crate::external::Value as ExternalValue;
use crate::string::AvmString;

pub fn call<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Result<Value<'gc>, Error<'gc>> {
    let function = this
        .as_object()
        .and_then(|this| this.as_host_function())
        .expect("HostFunction can only be created by the host")
        .function();

    let args = args
        .iter()
        .map(|arg| ExternalValue::from_avm2(activation, arg))
        .collect::<Result<Vec<_>, _>>()?;

    match function.call(activation.context, &args) {
        Ok(result) => Ok(result.into_avm2(activation.context)),
        Err(message) => {
            let message = AvmString::new_utf8(activation.gc(), message);
            let error = activation.avm2().classes().error;
            let error = error.construct(activation, &[message.into()])?;
            Err(Error::from_value(activation, error))
        }
    }
}
