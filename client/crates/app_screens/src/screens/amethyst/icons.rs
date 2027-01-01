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

const CHROME_ICONS: [(&str, IconId); 26] = [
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
    ("Pawprint", icons::PAWPRINT),
    ("Keyhole", icons::KEYHOLE),
];

const SECTION_ICONS: [(&str, IconId); 6] = [
    ("Cards", icons::CARDS),
    ("Monitor", icons::MONITOR),
    ("Access.", icons::ACCESSIBILITY),
    ("Volume", icons::VOLUME),
    ("Globe", icons::GLOBE),
    ("Keyboard", icons::KEYBOARD),
];

const MARK_ICONS: [(&str, IconId); 26] = [
    ("Lock", icons::LOCK),
    ("Book", icons::BOOK),
    ("Airbend", icons::AIRBEND),
    ("Warp", icons::WARP),
    ("Earthbend", icons::EARTHBEND),
    ("Monstrous", icons::MONSTROUS),
    ("Chain", icons::CHAIN),
    ("Stun", icons::STUN),
    ("Shield", icons::SHIELD),
    ("Saddled", icons::SADDLED),
    ("Suspected", icons::SUSPECTED),
    ("Mayhem", icons::MAYHEM),
    ("Gift", icons::GIFT),
    ("Spectacle", icons::SPECTACLE),
    ("Improvise", icons::IMPROVISE),
    ("Revolt", icons::REVOLT),
    ("Omen", icons::OMEN),
    ("Escape", icons::ESCAPE),
    ("Plot", icons::PLOT),
    ("Exhaust", icons::EXHAUST),
    ("Party", icons::PARTY),
    ("Case", icons::LAMP),
    ("Speed", icons::SPEED_UP),
    ("Speed dn.", icons::SPEED_DOWN),
    ("No speed", icons::SPEED_UP_OUTLINED),
    ("No sp. dn.", icons::SPEED_DOWN_OUTLINED),
];

/// The names of the ability tiles' icons, in the order of `AbilityIcon::ALL`.
const ABILITY_NAMES: [&str; 22] = [
    "Flying",
    "Reach",
    "First St.",
    "Double St.",
    "Vigilance",
    "Haste",
    "Trample",
    "Menace",
    "Lifelink",
    "Death.",
    "Hexproof",
    "Ward",
    "Shroud",
    "Indestr.",
    "Protect.",
    "Defender",
    "No Attack",
    "No Block",
    "Evasion",
    "Phasing",
    "Other",
    "Lost",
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
        .map(|(name, id)| tile(name, id, color::TEXT));
    let steps_filled = STEP_NAMES
        .into_iter()
        .zip(icons::STEPS)
        .map(|(name, id)| tile(name, id, color::HEADING));
    let steps_outlined = STEP_NAMES
        .into_iter()
        .zip(icons::STEPS_OUTLINED)
        .map(|(name, id)| tile(name, id, color::SILVER));
    let pad = PadButton::ALL
        .into_iter()
        .map(|button| tile(pad_label(button), icons::pad_icon(button), color::TEXT));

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
                    .map(|(name, id)| tile(name, id, color::TEXT)),
            )],
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_icons_sections()),
            [grid(
                SECTION_ICONS
                    .into_iter()
                    .map(|(name, id)| tile(name, id, color::HEADING)),
            )],
        ))
        .child(preferences::heading(
            icons::SHIELD,
            &words.format(&Msg::screen_amethyst_icons_marks()),
            [
                grid(
                    MARK_ICONS
                        .into_iter()
                        .map(|(name, id)| tile(name, id, color::HEADING)),
                ),
                grid(
                    ABILITY_NAMES
                        .into_iter()
                        .zip(icons::AbilityIcon::ALL)
                        .map(|(name, ability)| tile(name, ability.id(), color::HEADING)),
                ),
            ],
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
        .width(size::TARGET + size::CHECK)
        .padding(space::S)
        .gap(space::S)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .shrink(0.0)
        .radius(size::FIELD_RADIUS)
        .background(color::FIELD)
        .border((color::RIM, size::HAIRLINE))
        .child(glyph)
        .child(
            text(label)
                .style(type_style::BINDING)
                .color(color::SILVER)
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
