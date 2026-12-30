//! The object behind a function that the host gives to a movie.

use crate::avm2::activation::Activation;
use crate::avm2::object::TObject;
use crate::avm2::object::script_object::ScriptObjectData;
use crate::external::HostFunction;
use core::fmt;
use gc_arena::{Collect, Gc, GcWeak};
use ruffle_common::utils::HasPrefixField;

/// Owns a [`HostFunction`]. The movie only sees the object's method `call`, bound to it.
#[derive(Clone, Collect, Copy)]
#[collect(no_drop)]
pub struct HostFunctionObject<'gc>(pub Gc<'gc, HostFunctionObjectData<'gc>>);

#[derive(Clone, Collect, Copy, Debug)]
#[collect(no_drop)]
pub struct HostFunctionObjectWeak<'gc>(pub GcWeak<'gc, HostFunctionObjectData<'gc>>);

impl fmt::Debug for HostFunctionObject<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostFunctionObject")
            .field("ptr", &Gc::as_ptr(self.0))
            .finish()
    }
}

#[derive(Collect, HasPrefixField)]
#[collect(no_drop)]
#[repr(C, align(8))]
pub struct HostFunctionObjectData<'gc> {
    /// Base script object
    base: ScriptObjectData<'gc>,

    #[collect(require_static)]
    function: HostFunction,
}

impl<'gc> TObject<'gc> for HostFunctionObject<'gc> {
    fn gc_base(&self) -> Gc<'gc, ScriptObjectData<'gc>> {
        HasPrefixField::as_prefix_gc(self.0)
    }
}

impl<'gc> HostFunctionObject<'gc> {
    pub fn new(activation: &mut Activation<'_, 'gc>, function: HostFunction) -> Self {
        let class = activation.avm2().classes().hostfunction;
        let base = ScriptObjectData::new(class);
        HostFunctionObject(Gc::new(
            activation.gc(),
            HostFunctionObjectData { base, function },
        ))
    }

    pub fn function(self) -> HostFunction {
        self.0.function.clone()
    }
}
