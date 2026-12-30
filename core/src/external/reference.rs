//! References that let a host use a movie's objects themselves rather than copies of them,
//! and give a movie functions of its own.
//!
//! See [`ExternalInterfaceProvider::uses_object_references`](super::ExternalInterfaceProvider).

use super::Value;
use crate::avm2::activation::Activation;
use crate::avm2::object::{HostFunctionObject, Object, TObject as _};
use crate::avm2::property::Property;
use crate::avm2::{Error, FunctionArgs, Multiname, Value as Avm2Value};
use crate::context::UpdateContext;
use crate::display_object::TDisplayObject as _;
use crate::string::AvmString;
use gc_arena::{DynamicRoot, Gc, Rootable};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// A reference to an AVM2 object of a running movie.
///
/// The object stays alive as long as the reference or a clone of it does. Two references are
/// equal if they stand for the same object. A reference must only be used with the player
/// that it came from, and panics otherwise.
///
/// Members are found by their public name, as ActionScript code outside the class would find
/// them. The methods return the text of the ActionScript error if the movie throws one.
#[derive(Clone)]
pub struct ObjectReference {
    root: DynamicRoot<Rootable![Object<'_>]>,
    /// The address of the object. It can't be reused while `root` keeps the object alive.
    address: usize,
}

impl ObjectReference {
    pub(crate) fn new<'gc>(context: &UpdateContext<'gc>, object: Object<'gc>) -> Self {
        let mc = context.gc();
        Self {
            root: context.dynamic_root.stash(mc, Gc::new(mc, object)),
            address: object.as_ptr().addr(),
        }
    }

    /// The object of the movie's document class, once it has been constructed.
    pub fn document(context: &UpdateContext<'_>) -> Option<Self> {
        let object = context.stage.root_clip()?.object2()?;
        Some(Self::new(context, object.into()))
    }

    /// Looks up a public class or other definition of the movie, such as `flash.display.Sprite`.
    pub fn definition(context: &mut UpdateContext<'_>, name: &str) -> Result<Value, String> {
        let name = AvmString::new_utf8(context.gc(), name);
        let mut activation = host_activation(context);
        let result = activation
            .domain()
            .get_defined_value_handling_vector(&mut activation, name)
            .and_then(|value| Value::from_avm2(&mut activation, value));
        result.map_err(|e| error_text(&mut activation, e))
    }

    pub(crate) fn fetch<'gc>(&self, context: &UpdateContext<'gc>) -> Object<'gc> {
        *context.dynamic_root.fetch(&self.root)
    }

    /// The qualified name of the object's class, such as `flash.display::Sprite`.
    pub fn class_name(&self, context: &mut UpdateContext<'_>) -> String {
        let class = self.fetch(context).instance_class();
        class.name().to_qualified_name(context.gc()).to_string()
    }

    /// Whether the object has a member of this name.
    pub fn has(&self, context: &mut UpdateContext<'_>, name: &str) -> bool {
        let object = Avm2Value::from(self.fetch(context));
        let name = AvmString::new_utf8(context.gc(), name);
        object.has_public_property(name, &mut host_activation(context))
    }

    /// Reads a member. A method is returned as a reference to a bound function.
    pub fn get(&self, context: &mut UpdateContext<'_>, name: &str) -> Result<Value, String> {
        let object = Avm2Value::from(self.fetch(context));
        let name = AvmString::new_utf8(context.gc(), name);
        let mut activation = host_activation(context);
        let result = object
            .get_public_property(name, &mut activation)
            .and_then(|value| Value::from_avm2(&mut activation, value));
        result.map_err(|e| error_text(&mut activation, e))
    }

    /// Writes a member. The value is converted to the type that the class declares.
    pub fn set(
        &self,
        context: &mut UpdateContext<'_>,
        name: &str,
        value: Value,
    ) -> Result<(), String> {
        let object = Avm2Value::from(self.fetch(context));
        let name = AvmString::new_utf8(context.gc(), name);
        let value = value.into_avm2(context);
        let mut activation = host_activation(context);
        let result = object.set_public_property(name, value, &mut activation);
        result.map_err(|e| error_text(&mut activation, e))
    }

    /// Calls a method, or a function that a member holds.
    pub fn call(
        &self,
        context: &mut UpdateContext<'_>,
        name: &str,
        args: impl IntoIterator<Item = Value>,
    ) -> Result<Value, String> {
        let object = Avm2Value::from(self.fetch(context));
        let name = AvmString::new_utf8(context.gc(), name);
        let args: Vec<_> = args.into_iter().map(|a| a.into_avm2(context)).collect();
        let mut activation = host_activation(context);
        let result = object
            .call_public_property(name, FunctionArgs::from_slice(&args), &mut activation)
            .and_then(|value| Value::from_avm2(&mut activation, value));
        result.map_err(|e| error_text(&mut activation, e))
    }

    /// Makes an instance of the class that this refers to, as `new` does.
    pub fn construct(
        &self,
        context: &mut UpdateContext<'_>,
        args: impl IntoIterator<Item = Value>,
    ) -> Result<Value, String> {
        let class = Avm2Value::from(self.fetch(context));
        let args: Vec<_> = args.into_iter().map(|a| a.into_avm2(context)).collect();
        let mut activation = host_activation(context);
        let result = class
            .construct(&mut activation, FunctionArgs::from_slice(&args))
            .and_then(|value| Value::from_avm2(&mut activation, value));
        result.map_err(|e| error_text(&mut activation, e))
    }
}

impl PartialEq for ObjectReference {
    fn eq(&self, other: &Self) -> bool {
        self.address == other.address
    }
}

impl Eq for ObjectReference {}

impl Hash for ObjectReference {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.address.hash(state);
    }
}

impl fmt::Debug for ObjectReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ObjectReference")
    }
}

type HostClosure = dyn Fn(&mut UpdateContext<'_>, &[Value]) -> Result<Value, String>;

/// A function of the host that a movie can hold and call like one of its own.
///
/// An `Err` is thrown in the movie as an `Error` with that message.
///
/// The movie owns the closure as long as it keeps the function. If the closure in turn owns
/// an [`ObjectReference`] to whatever holds the function, neither is ever freed.
#[derive(Clone)]
pub struct HostFunction(Rc<HostClosure>);

impl HostFunction {
    pub fn new(
        function: impl Fn(&mut UpdateContext<'_>, &[Value]) -> Result<Value, String> + 'static,
    ) -> Self {
        Self(Rc::new(function))
    }

    pub(crate) fn call(
        &self,
        context: &mut UpdateContext<'_>,
        args: &[Value],
    ) -> Result<Value, String> {
        (self.0)(context, args)
    }

    /// Creates the ActionScript function: a method bound to an object that owns the closure.
    pub(crate) fn into_avm2<'gc>(self, context: &mut UpdateContext<'gc>) -> Avm2Value<'gc> {
        let mut activation = Activation::from_nothing(context);
        let object = Avm2Value::from(HostFunctionObject::new(&mut activation, self));
        let name = AvmString::new_utf8(activation.gc(), "call");
        let name = Multiname::new(activation.avm2().find_public_namespace(), name);
        let vtable = object.vtable(&mut activation);
        let Some(Property::Method { disp_id }) = vtable.get_trait(&name) else {
            unreachable!("HostFunction declares this method");
        };
        // Getting the property would keep the closure alive until the player is closed.
        vtable
            .make_bound_method(activation.context, object, disp_id)
            .into()
    }
}

impl PartialEq for HostFunction {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for HostFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostFunction")
    }
}

/// Runs code in the domain of the root movie, as a callback of `ExternalInterface` does.
fn host_activation<'a, 'gc>(context: &'a mut UpdateContext<'gc>) -> Activation<'a, 'gc> {
    let domain = context
        .library
        .library_for_movie(*context.root_swf)
        .and_then(|library| library.try_avm2_domain());
    match domain {
        Some(domain) => Activation::from_domain(context, domain),
        None => Activation::from_nothing(context),
    }
}

fn error_text<'gc>(activation: &mut Activation<'_, 'gc>, error: Error<'gc>) -> String {
    match error.as_avm_error() {
        Some(value) => match value.coerce_to_string(activation) {
            Ok(text) => text.to_string(),
            Err(_) => "<failed to display AVM error>".to_string(),
        },
        None => format!("{error:?}"),
    }
}
