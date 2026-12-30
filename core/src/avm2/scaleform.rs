//! The classes of the package `scaleform.gfx`.
//!
//! Movies made for Scaleform contain these classes themselves, with methods that do nothing, so
//! that they also run in Flash Player. Scaleform puts its own methods in their place, and so
//! does [`replacements`] if a host asked for it. The classes stay those of the movie.
//!
//! Methods that aren't listed in [`replacement`] keep the movie's code. The program has one
//! controller here, number 0, in focus group 0.
//!
//! Reference: "ActionScript 3 Extensions Reference" in Autodesk's
//! [Scaleform Help](https://help.autodesk.com/cloudhelp/ENU/Scaleform-Help/scaleform_help/as3_reference.html).

use crate::avm2::method::NativeMethodImpl;
use crate::avm2::object::{EventObject, TObject as _};
use crate::avm2::parameters::ParametersExt;
use crate::avm2::{Activation, Error, FunctionArgs, QName, Value};
use crate::context::UpdateContext;
use crate::display_object::{
    DisplayObject, EditText, InteractiveObject, TDisplayObject, TInteractiveObject, TextAutoSize,
    VerticalAlign,
};
use crate::events::{KeyCode, MouseButton};
use crate::focus_tracker::NavigationDirection;
use crate::scaleform::ScaleformHost;
use crate::string::{AvmString, WStr};
use fnv::FnvHashMap;
use gc_arena::Collect;
use std::rc::Rc;
use swf::avm2::types::{AbcFile, Index, Multiname, Namespace as AbcNamespace, TraitKind};
use swf::{Color, Point, Twips};

const PACKAGE: &str = "scaleform.gfx";

/// The state behind the classes.
#[derive(Collect)]
#[collect(no_drop)]
pub struct Scaleform<'gc> {
    #[collect(require_static)]
    pub host: Rc<dyn ScaleformHost>,

    /// `Extensions.enabled`. Mouse, keyboard and focus events are then of the classes in
    /// `scaleform.gfx`, and other mouse buttons cause the events of the left one too.
    extensions_enabled: bool,

    /// `Extensions.noInvisibleAdvance`. The timelines of invisible clips then stand still.
    pub no_invisible_advance: bool,

    /// `FocusManager.alwaysEnableArrowKeys`. Arrow keys then move the focus even if it has no highlight.
    pub always_enable_arrow_keys: bool,

    /// `FocusManager.disableFocusKeys`. Tab and the arrow keys then don't move the focus.
    pub disable_focus_keys: bool,

    /// `FocusManager.setModalClip`. Tab and the arrow keys only move the focus inside this clip.
    pub modal_clip: Option<DisplayObject<'gc>>,
}

impl Scaleform<'_> {
    pub fn new(host: Rc<dyn ScaleformHost>) -> Self {
        Self {
            host,
            extensions_enabled: false,
            no_invisible_advance: false,
            always_enable_arrow_keys: false,
            disable_focus_keys: false,
            modal_clip: None,
        }
    }
}

/// Finds the methods of a file that Scaleform replaces, by their index.
pub fn replacements(abc: &AbcFile) -> FnvHashMap<u32, NativeMethodImpl> {
    let mut found = FnvHashMap::default();
    for (instance, class) in abc.instances.iter().zip(&abc.classes) {
        let Some((PACKAGE_BYTES, class_name)) = public_name(abc, instance.name) else {
            continue;
        };
        for r#trait in &class.traits {
            let (kind, method) = match r#trait.kind {
                TraitKind::Method { method, .. } => (Kind::Method, method),
                TraitKind::Getter { method, .. } => (Kind::Getter, method),
                TraitKind::Setter { method, .. } => (Kind::Setter, method),
                _ => continue,
            };
            if let Some((_, name)) = public_name(abc, r#trait.name)
                && let Some(native) = replacement(class_name, kind, name)
            {
                found.insert(method.0, native);
            }
        }
    }
    found
}

const PACKAGE_BYTES: &[u8] = PACKAGE.as_bytes();

/// The package and name behind a public name.
fn public_name(abc: &AbcFile, name: Index<Multiname>) -> Option<(&[u8], &[u8])> {
    // Zero stands for any name in these tables, so they start at one.
    let pool = &abc.constant_pool;
    let string = |index: Index<_>| Some(&pool.strings.get((index.0 as usize).checked_sub(1)?)?[..]);
    let Multiname::QName { namespace, name } =
        pool.multinames.get((name.0 as usize).checked_sub(1)?)?
    else {
        return None;
    };
    match pool
        .namespaces
        .get((namespace.0 as usize).checked_sub(1)?)?
    {
        AbcNamespace::Package(package) => {
            Some((string(*package).unwrap_or_default(), string(*name)?))
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Method,
    Getter,
    Setter,
}

fn replacement(class: &[u8], kind: Kind, name: &[u8]) -> Option<NativeMethodImpl> {
    use Kind::{Getter, Method, Setter};
    Some(match (class, kind, name) {
        (b"Extensions", Getter, b"isScaleform") => is_scaleform,
        (b"Extensions", Getter, b"numControllers") => num_controllers,
        (b"Extensions", Getter, b"enabled") => get_enabled,
        (b"Extensions", Setter, b"enabled") => set_enabled,
        (b"Extensions", Getter, b"noInvisibleAdvance") => get_no_invisible_advance,
        (b"Extensions", Setter, b"noInvisibleAdvance") => set_no_invisible_advance,
        (b"Extensions", Method, b"getTopMostEntity") => get_top_most_entity,
        (b"Extensions", Method, b"getMouseTopMostEntity") => get_mouse_top_most_entity,

        (b"FocusManager", Getter, b"alwaysEnableArrowKeys") => get_always_enable_arrow_keys,
        (b"FocusManager", Setter, b"alwaysEnableArrowKeys") => set_always_enable_arrow_keys,
        (b"FocusManager", Getter, b"disableFocusKeys") => get_disable_focus_keys,
        (b"FocusManager", Setter, b"disableFocusKeys") => set_disable_focus_keys,
        (b"FocusManager", Method, b"findFocus") => find_focus,
        (b"FocusManager", Method, b"moveFocus") => move_focus,
        (b"FocusManager", Method, b"getFocus") => get_focus,
        (b"FocusManager", Method, b"setFocus") => set_focus,
        (b"FocusManager", Method, b"getModalClip") => get_modal_clip,
        (b"FocusManager", Method, b"setModalClip") => set_modal_clip,
        (b"FocusManager", Getter, b"numFocusGroups") => num_focus_groups,
        (b"FocusManager", Method, b"getControllerFocusGroup") => get_controller_focus_group,
        (b"FocusManager", Method, b"getControllerMaskByFocusGroup") => {
            get_controller_mask_by_focus_group
        }

        (b"InteractiveObjectEx", Method, b"getHitTestDisable") => get_hit_test_disable,
        (b"InteractiveObjectEx", Method, b"setHitTestDisable") => set_hit_test_disable,

        (b"TextFieldEx", Method, b"appendHtml") => append_html,
        (b"TextFieldEx", Method, b"getTextAutoSize") => get_text_auto_size,
        (b"TextFieldEx", Method, b"setTextAutoSize") => set_text_auto_size,
        (b"TextFieldEx", Method, b"getVerticalAlign") => get_vertical_align,
        (b"TextFieldEx", Method, b"setVerticalAlign") => set_vertical_align,
        (b"TextFieldEx", Method, b"getVerticalAutoSize") => get_vertical_auto_size,
        (b"TextFieldEx", Method, b"setVerticalAutoSize") => set_vertical_auto_size,
        (b"TextFieldEx", Method, b"getSelectionTextColor") => get_selection_text_color,
        (b"TextFieldEx", Method, b"setSelectionTextColor") => set_selection_text_color,
        (b"TextFieldEx", Method, b"getSelectionBkgColor") => get_selection_background_color,
        (b"TextFieldEx", Method, b"setSelectionBkgColor") => set_selection_background_color,
        _ => return None,
    })
}

type Answer<'gc> = Result<Value<'gc>, Error<'gc>>;

/// The state. There is one whenever a method of this file runs, as only a host's request puts them in place.
fn state<'a, 'gc>(activation: &'a mut Activation<'_, 'gc>) -> &'a mut Scaleform<'gc> {
    let state = activation.context.avm2.scaleform.as_mut();
    state.expect("methods are only replaced for Scaleform")
}

/// Defines the getter and setter of a flag in the state.
macro_rules! flag {
    ($field:ident, $get:ident, $set:ident) => {
        fn $get<'gc>(
            activation: &mut Activation<'_, 'gc>,
            _this: Value<'gc>,
            _args: FunctionArgs<'_, 'gc>,
        ) -> Answer<'gc> {
            Ok(state(activation).$field.into())
        }

        fn $set<'gc>(
            activation: &mut Activation<'_, 'gc>,
            _this: Value<'gc>,
            args: FunctionArgs<'_, 'gc>,
        ) -> Answer<'gc> {
            state(activation).$field = args.get_bool(0);
            Ok(Value::Undefined)
        }
    };
}

flag!(extensions_enabled, get_enabled, set_enabled);
flag!(
    no_invisible_advance,
    get_no_invisible_advance,
    set_no_invisible_advance
);
flag!(
    always_enable_arrow_keys,
    get_always_enable_arrow_keys,
    set_always_enable_arrow_keys
);
flag!(
    disable_focus_keys,
    get_disable_focus_keys,
    set_disable_focus_keys
);

fn is_scaleform<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(true.into())
}

fn num_controllers<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(1.into())
}

fn num_focus_groups<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(1.into())
}

fn get_controller_focus_group<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(0.into())
}

fn get_controller_mask_by_focus_group<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(u32::from(args.get_u32(0) == 0).into())
}

/// The object at a point of the stage.
///
/// This finds objects that can receive events, and not, for example, a shape inside one. The
/// argument `testAll`, which limits the search to objects that listen for some event, is ignored.
fn top_most<'gc>(activation: &mut Activation<'_, 'gc>, point: Point<Twips>) -> Answer<'gc> {
    let found = crate::player::run_mouse_pick(activation.context, point, false);
    Ok(found.map_or(Value::Null, |o| o.as_displayobject().object2_or_null()))
}

fn get_top_most_entity<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let point = Point::from_pixels(args.get_f64(0), args.get_f64(1));
    // Picking expects a position in the window, as the mouse has.
    let point = activation.context.stage.local_to_global_matrix() * point;
    top_most(activation, point)
}

fn get_mouse_top_most_entity<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let point = *activation.context.mouse_position;
    top_most(activation, point)
}

fn interactive<'gc>(args: FunctionArgs<'_, 'gc>, index: usize) -> Option<InteractiveObject<'gc>> {
    args.try_get_object(index)?
        .as_display_object()?
        .as_interactive()
}

fn object_or_null(object: Option<InteractiveObject<'_>>) -> Value<'_> {
    object.map_or(Value::Null, |o| o.as_displayobject().object2_or_null())
}

fn get_focus<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    Ok(object_or_null(activation.context.focus_tracker.get()))
}

fn set_focus<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let focus = activation.context.focus_tracker;
    focus.set(interactive(args, 0), activation.context);
    Ok(Value::Undefined)
}

fn get_modal_clip<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let clip = state(activation).modal_clip;
    Ok(clip.map_or(Value::Null, |clip| clip.object2_or_null()))
}

fn set_modal_clip<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let clip = args.try_get_object(0).and_then(|o| o.as_display_object());
    state(activation).modal_clip = clip;
    Ok(Value::Undefined)
}

/// A key that moves the focus.
#[derive(Clone, Copy)]
pub enum FocusKey {
    Tab { reverse: bool },
    Arrow(NavigationDirection),
}

impl FocusKey {
    fn from_name(name: &WStr) -> Option<Self> {
        Some(match name.to_utf8_lossy().as_ref() {
            "tab" => Self::Tab { reverse: false },
            "shifttab" => Self::Tab { reverse: true },
            "up" => Self::Arrow(NavigationDirection::Up),
            "down" => Self::Arrow(NavigationDirection::Down),
            "left" => Self::Arrow(NavigationDirection::Left),
            "right" => Self::Arrow(NavigationDirection::Right),
            _ => return None,
        })
    }

    fn code(self) -> KeyCode {
        match self {
            Self::Tab { .. } => KeyCode::TAB,
            Self::Arrow(direction) => direction.key(),
        }
    }
}

/// `findFocus(keyToSimulate, parentMovie, loop, startFromMovie, includeFocusEnabledChars, controllerIdx)`
fn find_focus<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let Some(key) = args.try_get_string(0).and_then(|n| FocusKey::from_name(&n)) else {
        return Ok(Value::Null);
    };
    let context = &mut *activation.context;
    let parent = args.try_get_object(1).and_then(|o| o.as_display_object());
    let start = interactive(args, 3);
    let focus = context.focus_tracker;
    let found = focus.find(context, key, parent, args.get_bool(2), start);
    Ok(object_or_null(found))
}

/// `moveFocus(keyToSimulate, startFromMovie, includeFocusEnabledChars, controllerIdx)`
fn move_focus<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let Some(key) = args.try_get_string(0).and_then(|n| FocusKey::from_name(&n)) else {
        return Ok(Value::Null);
    };
    let context = &mut *activation.context;
    let focus = context.focus_tracker;
    // As with the key itself, only Tab starts over at the end.
    let cycle = matches!(key, FocusKey::Tab { .. });
    let found = focus.find(context, key, None, cycle, interactive(args, 1));
    if found.is_some() {
        focus.set_by_key(found, key.code(), context);
        focus.update_highlight(context);
    }
    Ok(object_or_null(found))
}

fn get_hit_test_disable<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let disabled = interactive(args, 0).is_some_and(|o| o.as_displayobject().hit_test_disable());
    Ok(disabled.into())
}

fn set_hit_test_disable<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let Some(object) = interactive(args, 0) {
        let object = object.as_displayobject();
        object.set_hit_test_disable(args.get_bool(1));
    }
    Ok(Value::Undefined)
}

fn text_field<'gc>(args: FunctionArgs<'_, 'gc>) -> Option<EditText<'gc>> {
    args.try_get_object(0)?.as_display_object()?.as_edit_text()
}

fn append_html<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let (Some(field), Some(html)) = (text_field(args), args.try_get_string(1)) {
        field.append_html_text(&html, activation.context);
    }
    Ok(Value::Undefined)
}

fn get_text_auto_size<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let name = match text_field(args).map(|f| f.text_auto_size()) {
        Some(TextAutoSize::Shrink) => "shrink",
        Some(TextAutoSize::Fit) => "fit",
        _ => "none",
    };
    Ok(AvmString::new_utf8(activation.gc(), name).into())
}

fn set_text_auto_size<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let (Some(field), Some(name)) = (text_field(args), args.try_get_string(1)) {
        let mode = match name.to_utf8_lossy().as_ref() {
            "shrink" => TextAutoSize::Shrink,
            "fit" => TextAutoSize::Fit,
            _ => TextAutoSize::None,
        };
        field.set_text_auto_size(mode, activation.context);
    }
    Ok(Value::Undefined)
}

fn align_name(align: Option<VerticalAlign>) -> &'static str {
    match align {
        Some(VerticalAlign::Top) => "top",
        Some(VerticalAlign::Center) => "center",
        Some(VerticalAlign::Bottom) => "bottom",
        None => "none",
    }
}

fn align_from_name(name: &WStr) -> Option<VerticalAlign> {
    match name.to_utf8_lossy().as_ref() {
        "top" => Some(VerticalAlign::Top),
        "center" => Some(VerticalAlign::Center),
        "bottom" => Some(VerticalAlign::Bottom),
        _ => None,
    }
}

fn get_vertical_align<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let name = align_name(text_field(args).and_then(|f| f.vertical_align()));
    Ok(AvmString::new_utf8(activation.gc(), name).into())
}

fn set_vertical_align<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let (Some(field), Some(name)) = (text_field(args), args.try_get_string(1)) {
        field.set_vertical_align(align_from_name(&name));
    }
    Ok(Value::Undefined)
}

fn get_vertical_auto_size<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let name = align_name(text_field(args).and_then(|f| f.vertical_auto_size()));
    Ok(AvmString::new_utf8(activation.gc(), name).into())
}

fn set_vertical_auto_size<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let (Some(field), Some(name)) = (text_field(args), args.try_get_string(1)) {
        field.set_vertical_auto_size(align_from_name(&name), activation.context);
    }
    Ok(Value::Undefined)
}

/// A color argument. One without an alpha is opaque.
fn color(value: u32) -> Color {
    let alpha = match (value >> 24) as u8 {
        0 => 255,
        alpha => alpha,
    };
    Color::from_rgb(value & 0xFF_FFFF, alpha)
}

fn get_selection_text_color<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let [text, _] = text_field(args).map_or([None; 2], |f| f.selection_colors());
    Ok(text.unwrap_or(Color::WHITE).to_rgba().into())
}

fn set_selection_text_color<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let Some(field) = text_field(args) {
        let [_, background] = field.selection_colors();
        field.set_selection_colors([Some(color(args.get_u32(1))), background]);
    }
    Ok(Value::Undefined)
}

fn get_selection_background_color<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    let [_, background] = text_field(args).map_or([None; 2], |f| f.selection_colors());
    Ok(background.unwrap_or(Color::BLACK).to_rgba().into())
}

fn set_selection_background_color<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Answer<'gc> {
    if let Some(field) = text_field(args) {
        let [text, _] = field.selection_colors();
        field.set_selection_colors([text, Some(color(args.get_u32(1)))]);
    }
    Ok(Value::Undefined)
}

/// Turns an event into one of the class in `scaleform.gfx` that extends its class, such as
/// `MouseEventEx`, if the movie enabled the extensions and has that class.
///
/// `None` if not. The new event has the values of the old one. The properties that the class
/// adds, such as the index of the controller, keep their initial value of zero.
pub fn extend_event<'gc>(
    activation: &mut Activation<'_, 'gc>,
    event: EventObject<'gc>,
    target: DisplayObject<'gc>,
    class_name: &'static str,
) -> Option<EventObject<'gc>> {
    if !activation
        .context
        .avm2
        .scaleform
        .as_ref()?
        .extensions_enabled
    {
        return None;
    }
    let library = activation
        .context
        .library
        .library_for_movie(target.movie())?;
    let domain = library.try_avm2_domain()?;
    let name = AvmString::new_utf8(activation.gc(), format!("{PACKAGE}.{class_name}"));
    let name = QName::from_qualified_name(name, activation.context);
    domain.get_defining_script(&name.into())?;
    let class = domain.get_defined_value(activation, name).ok()?;
    let class = class.as_object()?.as_class_object()?;

    // These classes have a constructor with one parameter, the type.
    let event_type = event.event().event_type();
    let extended = class.construct(activation, &[event_type.into()]).ok()?;
    let extended = extended.as_object()?;
    // A class starts with the slots of the class that it extends.
    if !extended.is_of_type(event.instance_class()) {
        return None;
    }
    for slot in 0..event.vtable().slot_count() {
        extended.set_slot_no_coerce(slot, event.get_slot(slot), activation.gc());
    }
    let extended = extended.as_event_object()?;
    *extended.event_mut(activation.gc()) = event.event().clone();
    Some(extended)
}

/// Turns a mouse event into a `MouseEventEx`, see [`extend_event`].
pub fn extend_mouse_event<'gc>(
    activation: &mut Activation<'_, 'gc>,
    event: EventObject<'gc>,
    target: DisplayObject<'gc>,
    button: MouseButton,
) -> Option<EventObject<'gc>> {
    let extended = extend_event(activation, event, target, "MouseEventEx")?;
    let index = match button {
        MouseButton::Left | MouseButton::Unknown => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
    };
    let name = AvmString::new_utf8(activation.gc(), "buttonIdx");
    Value::from(extended)
        .set_public_property(name, index.into(), activation)
        .ok()?;
    Some(extended)
}

/// Whether the timeline of this object should stand still because the movie turned off those of invisible clips.
pub fn is_advance_suppressed<'gc>(
    context: &UpdateContext<'gc>,
    object: DisplayObject<'gc>,
) -> bool {
    let scaleform = context.avm2.scaleform.as_ref();
    scaleform.is_some_and(|s| s.no_invisible_advance)
        && std::iter::successors(Some(object), |o| o.parent()).any(|o| !o.visible())
}
