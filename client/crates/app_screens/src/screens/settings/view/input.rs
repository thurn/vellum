//! The Input tab lists the current keyboard and controller bindings by context.

use super::super::Presentation;
use super::{Inputs, Message, compact, small, small_button};
use game_table::words::{Words, describe_key};
use kit_base::data::input::CONTEXTS;
use kit_base::tokens::{color, ratio, space, type_style};
use kit_frame::frame::Role;
use kit_scene::rebinds::{Device, Rebinds};
use kit_ui::element::{
    Align, Display, Element, Justify, Shown, TextAlign, Track, column, row, text,
};
use kit_ui::input::PadButton;
use kit_ui::widgets::{amethyst, icons};
use vellum_messages::Msg;

pub(super) fn rows(input: &Inputs) -> Vec<Element> {
    let menu = input.presentation == Presentation::Menu;
    let keyboard = input.words.format(&Msg::screen_input_keyboard());
    let controller = input.words.format(&Msg::screen_input_controller());
    let mut rows = Vec::new();
    if !menu {
        rows.push(header(input, &keyboard, &controller));
    }
    let rebinds = Rebinds::borrow(&input.data.input.actions, &input.input);
    for &context in CONTEXTS {
        let actions = rebinds
            .actions()
            .iter()
            .filter(|action| action.context == context)
            .map(|action| {
                entry_row(
                    input,
                    &action.id,
                    &action.label,
                    rebinds.binding(&action.id, Device::Keyboard),
                    rebinds.binding(&action.id, Device::Controller),
                    &keyboard,
                    &controller,
                )
            });
        let title = input.words.format(&context_label(context));
        if menu {
            if !rebinds
                .actions()
                .iter()
                .any(|action| action.context == context)
            {
                continue;
            }
            let mut group = column()
                .name(context)
                .gap(space::M - space::S)
                .shrink(0.0)
                .child(
                    text(&title)
                        .style(type_style::AMETHYST_LABEL)
                        .color(color::AMETHYST_HEADING)
                        .margin([0.0, 0.0, 0.0, space::M]),
                )
                .child(amethyst::preferences::rule());
            if !stack_devices(input) {
                group = group.child(header(input, &keyboard, &controller));
            }
            rows.push(group.children(actions));
            continue;
        }
        let mut group = actions.peekable();
        if group.peek().is_some() {
            rows.push(small(&title));
            rows.extend(group);
        }
    }
    if menu {
        let card = amethyst::Card::fit(input.window, compact(input));
        let reset = card
            .button(&input.words.format(&Msg::screen_input_reset()))
            .margin([space::M, 0.0, 0.0, 0.0])
            .on_press(Message::ResetInput);
        rows.push(with_notice(input, None, reset));
        return rows;
    }
    // Reset is a direct child of the scroll column, so keep its full button height.
    rows.push(
        focus_button(&input.words.format(&Msg::screen_input_reset()), false)
            .on_press(Message::ResetInput)
            .grow(0.0)
            .shrink(0.0),
    );
    rows
}

/// Keep the message in the same scroll target as the edited command.
/// A reset has a message of its own at the end of the list.
fn with_notice(input: &Inputs, action: Option<&str>, control: Element) -> Element {
    let mut group = column().shrink(0.0).gap(space::S).child(control);
    group.role = kit_frame::frame::Role::Custom("setting");
    if input.input_tab.notice_for.as_deref() == action
        && let Some(notice) = &input.input_tab.notice
    {
        group = group.child(
            text(notice)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_HEADING),
        );
    }
    group
}

fn caption(input: &Inputs, label: &str) -> Element {
    if input.presentation == Presentation::Menu {
        text(label)
            .style(type_style::AMETHYST_HELP)
            .color(color::AMETHYST_HEADING)
    } else {
        small(label)
    }
}

/// The menu card is narrower than the sheet on short displays. Keep
/// device names with their controls when the shortcuts need a whole row.
fn stack_devices(input: &Inputs) -> bool {
    compact(input) && input.presentation == Presentation::Menu
}

fn header(input: &Inputs, keyboard: &str, controller: &str) -> Element {
    let keyboard = caption(input, keyboard).text_align(TextAlign::Center);
    let controller = caption(input, controller).text_align(TextAlign::Center);
    if compact(input) {
        binding_pair().child(keyboard).child(controller)
    } else {
        binding_row(input.presentation == Presentation::Menu)
            .child(row())
            .child(keyboard)
            .child(controller)
    }
}

/// On compact windows, each action's label sits above its Keyboard and Controller buttons so that
/// long multi-modifier chords have half the sheet's width and stay at or above 11 points.
fn entry_row(
    input: &Inputs,
    id: &str,
    label: &str,
    key: Option<&str>,
    button: Option<&str>,
    keyboard: &str,
    controller: &str,
) -> Element {
    let keyboard_cell = cell(input, id, label, key, Device::Keyboard, keyboard);
    let controller_cell = cell(input, id, label, button, Device::Controller, controller);
    let menu = input.presentation == Presentation::Menu;
    let label = if menu {
        text(label)
            .style(type_style::AMETHYST_LABEL)
            .color(color::AMETHYST_TEXT)
    } else {
        small(label)
    }
    .min_width(0.0);
    let row = if stack_devices(input) {
        column()
            .name(id)
            .gap(space::S)
            .child(label)
            .child(caption(input, keyboard))
            .child(keyboard_cell)
            .child(caption(input, controller))
            .child(controller_cell)
    } else if compact(input) {
        column()
            .name(id)
            .gap(space::S)
            .child(label)
            .child(binding_pair().child(keyboard_cell).child(controller_cell))
    } else {
        binding_row(menu)
            .name(id)
            .child(label)
            .child(keyboard_cell)
            .child(controller_cell)
    };
    if menu {
        with_notice(input, Some(id), row)
    } else {
        row
    }
}

fn binding_pair() -> Element {
    row()
        .display(Display::Grid)
        .grid_template_columns(vec![Track::Fraction(1.0), Track::Fraction(1.0)])
        .gap(space::S)
        .align_items(Align::Center)
}

fn binding_row(menu: bool) -> Element {
    row()
        .display(Display::Grid)
        .grid_template_columns(if menu {
            vec![
                Track::Fraction(ratio::AMETHYST_BIND_ACTION),
                Track::Fraction(ratio::AMETHYST_BIND_KEY),
                Track::Fraction(ratio::AMETHYST_BIND_PAD),
            ]
        } else {
            vec![
                Track::Fraction(ratio::INPUT_ACTION_COLUMN),
                Track::Fraction(1.0),
                Track::Fraction(1.0),
            ]
        })
        .gap(if menu { 2.0 * space::S } else { space::S })
        .align_items(Align::Center)
}

fn cell(
    input: &Inputs,
    action_id: &str,
    action_label: &str,
    binding: Option<&str>,
    device: Device,
    heading: &str,
) -> Element {
    let capturing = input
        .input_tab
        .capture
        .as_ref()
        .is_some_and(|(id, dev)| id == action_id && *dev == device);
    let conflicted = input
        .input_tab
        .conflict
        .as_ref()
        .is_some_and(|(id, dev)| id == action_id && *dev == device);
    let label = if capturing {
        let prompt = match device {
            Device::Keyboard => Msg::screen_input_press_key(),
            Device::Controller => Msg::screen_input_press_button(),
        };
        input.words.format(&prompt)
    } else {
        binding
            .and_then(|binding| describe_binding(&input.words, device, binding, input.mac))
            .unwrap_or_else(|| input.words.format(&Msg::screen_input_unbound()))
    };
    // A bound controller button is shown as its icon, named by its label. The capture
    // prompt and an unbound slot stay words.
    let icon = match device {
        Device::Controller if !capturing => binding.and_then(pad_button).map(icons::pad_icon),
        _ => None,
    };
    let name = input
        .words
        .format(&Msg::screen_input_cell(action_label, heading));
    let bind = Message::Bind {
        action: action_id.to_owned(),
        device,
    };
    let lit = capturing || conflicted;
    if input.presentation == Presentation::Menu {
        return match icon {
            Some(icon) => amethyst::binding_icon(&name, icon, &label, lit),
            None => amethyst::binding(&name, &label, lit),
        }
        .on_press(bind);
    }
    let mut button = focus_button(&label, lit).name(&name).on_press(bind);
    if let Some(icon) = icon {
        let side = f32::from(icons::atlas_size(icon));
        let mut glyph = Element::new(Role::Icon)
            .name(&label)
            .width(side)
            .height(side)
            .shrink(0.0);
        glyph.style.color = button.style.color;
        glyph.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
        button.text = None;
        button = button
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(glyph);
    }
    button.style.padding = [0.0, space::S, 0.0, space::S];
    button.min_width(input.layout.target_points)
}

/// Formats a stored keyboard or controller binding for display.
#[must_use]
pub fn describe_binding(words: &Words, device: Device, binding: &str, mac: bool) -> Option<String> {
    match device {
        Device::Keyboard => Some(describe_key(words, binding, mac)).filter(|key| !key.is_empty()),
        Device::Controller => {
            pad_button(binding).map(|button| words.format(&controller_label(button)))
        }
    }
}

/// The controller button a stored binding names.
fn pad_button(binding: &str) -> Option<PadButton> {
    PadButton::ALL
        .into_iter()
        .find(|button| button.name() == binding)
}

fn focus_button(label: &str, chosen: bool) -> Element {
    let mut button = small_button(label, chosen);
    button.focus = true;
    button
}

fn context_label(context: &str) -> Msg {
    match context {
        "game" => Msg::screen_input_game(),
        "sheet" => Msg::screen_input_sheet(),
        "start" => Msg::screen_input_start(),
        "testing" => Msg::screen_input_testing(),
        _ => Msg::screen_input_global(),
    }
}

/// The button names refer to positions on an Xbox controller, wherever the player plays.
fn controller_label(button: PadButton) -> Msg {
    match button {
        PadButton::South => Msg::screen_pad_a(),
        PadButton::East => Msg::screen_pad_b(),
        PadButton::West => Msg::screen_pad_x(),
        PadButton::North => Msg::screen_pad_y(),
        PadButton::LeftShoulder => Msg::screen_pad_left_shoulder(),
        PadButton::RightShoulder => Msg::screen_pad_right_shoulder(),
        PadButton::LeftTrigger => Msg::screen_pad_left_trigger(),
        PadButton::RightTrigger => Msg::screen_pad_right_trigger(),
        PadButton::Start => Msg::screen_pad_menu(),
        PadButton::Select => Msg::screen_pad_view(),
        PadButton::DPadUp => Msg::screen_pad_up(),
        PadButton::DPadDown => Msg::screen_pad_down(),
        PadButton::DPadLeft => Msg::screen_pad_left(),
        PadButton::DPadRight => Msg::screen_pad_right(),
        PadButton::LeftStick => Msg::screen_pad_left_stick(),
        PadButton::RightStick => Msg::screen_pad_right_stick(),
    }
}
