use ruffle_core::context::UpdateContext;
use ruffle_core::external::{ExternalInterfaceProvider, HostFunction, ObjectReference};
use ruffle_core::external::{Value as ExternalValue, Value};

pub mod tests;

#[derive(Default)]
pub struct ExternalInterfaceTestProvider {}

impl ExternalInterfaceTestProvider {
    pub fn new() -> Self {
        Default::default()
    }
}

fn do_trace(context: &UpdateContext<'_>, args: &[ExternalValue]) -> ExternalValue {
    context.avm_trace(&format!("[ExternalInterface] trace: {args:?}"));
    "Traced!".into()
}

fn do_ping(context: &UpdateContext<'_>, _args: &[ExternalValue]) -> ExternalValue {
    context.avm_trace("[ExternalInterface] ping");
    "Pong!".into()
}

fn do_reentry(context: &mut UpdateContext<'_>, _args: &[ExternalValue]) -> ExternalValue {
    context.avm_trace("[ExternalInterface] starting reentry");
    if let Some(callback) = context.external_interface.get_callback("callWith") {
        callback.call(
            context,
            "callWith",
            ["trace".into(), "successful reentry!".into()],
        )
    } else {
        ExternalValue::Null
    }
}

impl ExternalInterfaceProvider for ExternalInterfaceTestProvider {
    fn call_method(
        &self,
        context: &mut UpdateContext<'_>,
        name: &str,
        args: &[ExternalValue],
    ) -> ExternalValue {
        match name {
            "trace" => do_trace(context, args),
            "ping" => do_ping(context, args),
            "reentry" => do_reentry(context, args),
            _ => Value::Null,
        }
    }

    fn on_callback_available(&self, _name: &str) {}

    fn get_id(&self) -> Option<String> {
        None
    }
}

/// A host that fills the fields of an object which the movie registers.
pub struct ObjectReferenceTestProvider;

fn show(context: &UpdateContext<'_>, what: &str, value: impl std::fmt::Debug) {
    context.avm_trace(&format!("[host] {what}: {value:?}"));
}

impl ExternalInterfaceProvider for ObjectReferenceTestProvider {
    fn call_method(
        &self,
        context: &mut UpdateContext<'_>,
        name: &str,
        args: &[ExternalValue],
    ) -> ExternalValue {
        show(context, name, args);
        let [Value::Reference(slots), Value::List(list)] = args else {
            return Value::Null;
        };

        let class = slots.class_name(context);
        show(context, "class", class);
        let known = ["add", "unknown", "hidden", "missing"].map(|n| slots.has(context, n));
        show(context, "has add, unknown, hidden, missing", known);

        let add = HostFunction::new(|context, args| {
            show(context, "add", args);
            match args {
                [Value::Number(a), Value::Number(b)] => Ok((a + b).into()),
                _ => Err("two numbers expected".into()),
            }
        });
        let result = slots.set(context, "add", Value::Function(add));
        show(context, "set add", result);

        let fail = HostFunction::new(|context, args| {
            let [Value::Reference(movie)] = args else {
                return Err("one object expected".into());
            };
            let result = movie.call(context, "note", ["nested".into(), args[0].clone()]);
            show(context, "note during a call", result);
            Err("refused by the host".into())
        });
        let result = slots.set(context, "fail", Value::Function(fail));
        show(context, "set fail", result);

        for (name, value) in [("count", "7"), ("missing", "7"), ("hidden", "7")] {
            let result = slots.set(context, name, value.into());
            show(context, &format!("set {name}"), result);
        }
        let result = slots.get(context, "count");
        show(context, "get count", result);

        // The same object can arrive twice, and be found again.
        let Value::Reference(movie) = &list[0] else {
            return Value::Null;
        };
        show(context, "slots is the movie", slots == movie);

        // The host can make an object of a class that the movie defines.
        let Ok(Value::Reference(class)) = ObjectReference::definition(context, "Slots") else {
            return Value::Null;
        };
        let Ok(Value::Reference(made)) = class.construct(context, []) else {
            return Value::Null;
        };
        let name = made.class_name(context);
        show(context, "made", (name, made == *slots));
        let result = made.get(context, "count");
        show(context, "its count", result);
        let result = slots.construct(context, []);
        show(context, "construct an object", result);
        let result = ObjectReference::definition(context, "Missing");
        show(context, "definition of Missing", result);
        args[0].clone()
    }

    fn on_callback_available(&self, _name: &str) {}

    fn get_id(&self) -> Option<String> {
        None
    }

    fn uses_object_references(&self) -> bool {
        true
    }
}
