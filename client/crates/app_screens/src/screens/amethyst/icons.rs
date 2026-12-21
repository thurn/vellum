//! Icons & Symbols detail page: complete reference of the shared vector icon atlas across
//! interface chrome, section headings, permanent/counter marks, phases/steps, and controller
//! buttons.

use super::{help_note, icon_glyph};
use crate::screens::start::Inputs;
use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, TextAlign, column, row, text};
use kit_ui::input::PadButton;
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::{IconId, icons};
use vellum_messages::Msg;

const CHROME_ICONS: [(&str, IconId); 24] = [
    ("Amethyst", icons::AMETHYST),
    ("Wrench", icons::WRENCH),
    ("Gear", icons::GEAR),
    ("Bug", icons::BUG),
    ("Undo", icons::UNDO),
    ("Log", icons::LOG),
    ("Close", icons::CLOSE),
    ("Info", icons::INFO),
    ("Menu", icons::MENU),
    ("Exit", icons::EXIT),
    ("Crown", icons::CROWN),
    ("Person", icons::PERSON),
    ("Chip", icons::CHIP),
    ("Link", icons::LINK),
    ("Full Ctrl", icons::FULL_CONTROL),
    ("Play", icons::PLAY),
    ("Pass On", icons::PASS_ON),
    ("Speaker", icons::SPEAKER),
    ("Muted", icons::SPEAKER_OFF),
    ("Plus", icons::PLUS),
    ("Minus", icons::MINUS),
    ("Whole", icons::WHOLE),
    ("Glint", icons::GLINT),
    ("Scroll", icons::SCROLL_ARROWS),
];

const SECTION_ICONS: [(&str, IconId); 6] = [
    ("Cards", icons::CARDS),
    ("Monitor", icons::MONITOR),
    ("Access.", icons::ACCESSIBILITY),
    ("Volume", icons::VOLUME),
    ("Globe", icons::GLOBE),
    ("Keyboard", icons::KEYBOARD),
];

const MARK_ICONS: [(&str, IconId); 10] = [
    ("Lock", icons::LOCK),
    ("Book", icons::BOOK),
    ("Warp", icons::WARP),
    ("Earthbend", icons::EARTHBEND),
    ("Monstrous", icons::MONSTROUS),
    ("Chain", icons::CHAIN),
    ("Stun", icons::STUN),
    ("Shield", icons::SHIELD),
    ("Saddled", icons::SADDLED),
    ("D20", icons::D20),
];

const PHASE_NAMES: [&str; 5] = ["Begin", "Main 1", "Combat", "Main 2", "End"];

const STEP_NAMES: [&str; 12] = [
    "Untap", "Upkeep", "Draw", "Main 1", "Begin C.", "Attack", "Block", "Damage", "End C.",
    "Main 2", "End", "Cleanup",
];

pub(super) fn view(card: Card, input: &Inputs) -> Element {
    let words = input.words;

    let phases = PHASE_NAMES
        .into_iter()
        .zip(icons::PHASES)
        .map(|(name, id)| tile(name, id, color::AMETHYST_TEXT));
    let steps_filled = STEP_NAMES
        .into_iter()
        .zip(icons::STEPS)
        .map(|(name, id)| tile(name, id, color::AMETHYST_HEADING));
    let steps_outlined = STEP_NAMES
        .into_iter()
        .zip(icons::STEPS_OUTLINED)
        .map(|(name, id)| tile(name, id, color::AMETHYST_SILVER));
    let pad = PadButton::ALL.into_iter().map(|button| {
        tile(
            pad_label(button),
            icons::pad_icon(button),
            color::AMETHYST_TEXT,
        )
    });

    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_icons_summary()),
        ))
        .child(preferences::heading(
            icons::AMETHYST,
            &words.format(&Msg::screen_amethyst_icons_chrome()),
            [grid(
                CHROME_ICONS
                    .into_iter()
                    .map(|(name, id)| tile(name, id, color::AMETHYST_TEXT)),
            )],
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_icons_sections()),
            [grid(SECTION_ICONS.into_iter().map(|(name, id)| {
                tile(name, id, color::AMETHYST_HEADING)
            }))],
        ))
        .child(preferences::heading(
            icons::SHIELD,
            &words.format(&Msg::screen_amethyst_icons_marks()),
            [grid(MARK_ICONS.into_iter().map(|(name, id)| {
                tile(name, id, color::AMETHYST_HEADING)
            }))],
        ))
        .child(preferences::heading(
            icons::GLOBE,
            &words.format(&Msg::screen_amethyst_icons_phases()),
            [grid(phases), grid(steps_filled), grid(steps_outlined)],
        ))
        .child(preferences::heading(
            icons::KEYBOARD,
            &words.format(&Msg::screen_amethyst_icons_pad()),
            [grid(pad)],
        ))
}

fn grid(tiles: impl IntoIterator<Item = Element>) -> Element {
    row()
        .wrap(true)
        .gap(space::S)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .children(tiles)
}

fn tile(label: &str, id: IconId, tint: [u8; 4]) -> Element {
    let glyph = icon_glyph(id, tint);
    column()
        .width(size::AMETHYST_TARGET + size::AMETHYST_CHECK)
        .padding(space::S)
        .gap(space::S)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .shrink(0.0)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .background(color::AMETHYST_FIELD)
        .border((color::AMETHYST_RIM, size::AMETHYST_HAIRLINE))
        .child(glyph)
        .child(
            text(label)
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_SILVER)
                .text_align(TextAlign::Center)
                .fit(true)
                .min_width(0.0),
        )
}

const fn pad_label(button: PadButton) -> &'static str {
    match button {
        PadButton::South => "South",
        PadButton::East => "East",
        PadButton::West => "West",
        PadButton::North => "North",
        PadButton::LeftShoulder => "LB",
        PadButton::RightShoulder => "RB",
        PadButton::LeftTrigger => "LT",
        PadButton::RightTrigger => "RT",
        PadButton::Start => "Start",
        PadButton::Select => "Select",
        PadButton::DPadUp => "D-Up",
        PadButton::DPadDown => "D-Down",
        PadButton::DPadLeft => "D-Left",
        PadButton::DPadRight => "D-Right",
        PadButton::LeftStick => "LS",
        PadButton::RightStick => "RS",
    }
}
