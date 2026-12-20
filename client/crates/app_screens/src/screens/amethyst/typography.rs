//! Typography detail page: every Amethyst and game button type style rendered with its actual
//! bundled OFL typeface, size, and weight token.

use super::help_note;
use crate::screens::start::Inputs;
use kit_base::tokens::{color, shadow, space, type_style};
use kit_base::typography::TypeStyle;
use kit_ui::element::{Element, column, text};
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::icons;
use vellum_messages::Msg;

struct TypeSample {
    role: &'static str,
    meta: &'static str,
    sample: &'static str,
    style: TypeStyle,
    fit: bool,
    heading_color: bool,
    shadowed: bool,
}

const DISPLAY_SAMPLES: [TypeSample; 4] = [
    TypeSample {
        role: "Vellum Wordmark",
        meta: "Cinzel · 77 pt · 550",
        sample: "Vellum",
        style: type_style::AMETHYST_WORDMARK,
        fit: true,
        heading_color: false,
        shadowed: true,
    },
    TypeSample {
        role: "Page Title",
        meta: "Cinzel · 45.5 pt · 570",
        sample: "Settings",
        style: type_style::AMETHYST_SETTINGS_TITLE,
        fit: true,
        heading_color: false,
        shadowed: true,
    },
    TypeSample {
        role: "Section Heading",
        meta: "Cinzel · 25 pt · 560",
        sample: "Gameplay",
        style: type_style::AMETHYST_SETTINGS_SECTION,
        fit: true,
        heading_color: true,
        shadowed: false,
    },
    TypeSample {
        role: "Compact Section",
        meta: "Cinzel · 24 pt · 560",
        sample: "Graphics",
        style: type_style::AMETHYST_SECTION,
        fit: true,
        heading_color: true,
        shadowed: false,
    },
];

const CONTROL_SAMPLES: [TypeSample; 4] = [
    TypeSample {
        role: "Main Action",
        meta: "Crimson Pro · 34 pt · 590",
        sample: "Single Player",
        style: type_style::AMETHYST_ACTION,
        fit: true,
        heading_color: false,
        shadowed: true,
    },
    TypeSample {
        role: "In-Game Action Button",
        meta: "Crimson Pro · 24 pt · 590",
        sample: "Keep 7",
        style: type_style::BUTTON,
        fit: true,
        heading_color: false,
        shadowed: false,
    },
    TypeSample {
        role: "Control Caption",
        meta: "Crimson Pro · 21 pt · 550",
        sample: "Auto Order Triggered Abilities",
        style: type_style::AMETHYST_CAPTION,
        fit: false,
        heading_color: false,
        shadowed: false,
    },
    TypeSample {
        role: "Setting Label",
        meta: "Crimson Pro · 21 pt · 450",
        sample: "Reduce Motion",
        style: type_style::AMETHYST_LABEL,
        fit: false,
        heading_color: false,
        shadowed: false,
    },
];

const BODY_SAMPLES: [TypeSample; 4] = [
    TypeSample {
        role: "Field Value",
        meta: "Open Sans · 16 pt · 500",
        sample: "Enhanced · 1920 × 1080 · 100%",
        style: type_style::AMETHYST_VALUE,
        fit: false,
        heading_color: false,
        shadowed: false,
    },
    TypeSample {
        role: "Help & Notice Text",
        meta: "Open Sans · 15 pt · 400",
        sample: "Move focus with arrows or D-pad; Cancel unwinds one level at a time.",
        style: type_style::AMETHYST_HELP,
        fit: false,
        heading_color: false,
        shadowed: false,
    },
    TypeSample {
        role: "Binding Value",
        meta: "Open Sans · 14 pt · 500",
        sample: "Shift + Space · Esc",
        style: type_style::AMETHYST_BINDING,
        fit: false,
        heading_color: true,
        shadowed: false,
    },
    TypeSample {
        role: "Dock Turn Caption",
        meta: "Open Sans · Turn caption",
        sample: "Next · Pass Priority",
        style: type_style::TURN_CAPTION,
        fit: false,
        heading_color: true,
        shadowed: false,
    },
];

pub(super) fn view(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_typography_summary()),
        ))
        .child(preferences::heading(
            icons::BOOK,
            &words.format(&Msg::screen_amethyst_display_type()),
            DISPLAY_SAMPLES.iter().map(|item| sample_row(item, words)),
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_control_type()),
            CONTROL_SAMPLES.iter().map(|item| sample_row(item, words)),
        ))
        .child(preferences::heading(
            icons::INFO,
            &words.format(&Msg::screen_amethyst_body_type()),
            BODY_SAMPLES.iter().map(|item| sample_row(item, words)),
        ))
}

fn sample_row(item: &TypeSample, words: &game_table::words::Words) -> Element {
    let mut glyph = text(item.sample)
        .style(item.style)
        .color(if item.heading_color {
            color::AMETHYST_HEADING
        } else {
            color::AMETHYST_TEXT
        })
        .min_width(0.0);
    if item.fit {
        glyph = glyph.fit(true);
    }
    if item.shadowed {
        glyph = glyph.drop_shadow(shadow::OPENING_TITLE.to_vec());
    }
    column()
        .gap(space::S)
        .shrink(0.0)
        .margin([space::M, 0.0, space::M, 0.0])
        .child(
            text(&words.format(&Msg::screen_amethyst_type_meta(item.role, item.meta)))
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_SILVER)
                .min_width(0.0),
        )
        .child(glyph)
}
