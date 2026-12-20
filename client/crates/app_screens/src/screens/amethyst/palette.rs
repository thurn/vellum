//! Color & Materials detail page: Amethyst sRGB palette swatches, material gradients, and the
//! preserved MTG Arena gameplay colors.

use super::{help_note, pad_xy, specimen_card};
use crate::screens::start::Inputs;
use kit_base::paint::Gradient;
use kit_base::palette::Palette;
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_ui::element::{Align, Element, column, row, text};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::icons;
use vellum_messages::Msg;

pub(super) struct Swatch {
    pub name: &'static str,
    pub hex: &'static str,
    pub rgba: [u8; 4],
    pub note: &'static str,
}

pub(super) const CORE_SWATCHES: [Swatch; 6] = [
    Swatch {
        name: "Panel",
        hex: "#171D28",
        rgba: color::AMETHYST_PANEL,
        note: "Dark ink-blue glass surface",
    },
    Swatch {
        name: "Field",
        hex: "#303849",
        rgba: color::AMETHYST_FIELD,
        note: "Neutral fields and raised faces",
    },
    Swatch {
        name: "Selection",
        hex: "#38256C",
        rgba: color::AMETHYST_SELECTION,
        note: "Selected values and checked boxes",
    },
    Swatch {
        name: "Glow",
        hex: "#9775FF",
        rgba: color::AMETHYST_GLOW,
        note: "Active rim, spill, and nearby motes",
    },
    Swatch {
        name: "Heading",
        hex: "#D6C5FF",
        rgba: color::AMETHYST_HEADING,
        note: "Section headings and line icons",
    },
    Swatch {
        name: "Text",
        hex: "#F4F2FA",
        rgba: color::AMETHYST_TEXT,
        note: "Primary near-white text",
    },
];

const SUPPORTING_SWATCHES: [Swatch; 5] = [
    Swatch {
        name: "Silver",
        hex: "#969DB6",
        rgba: color::AMETHYST_SILVER,
        note: "Structural hairlines and borders",
    },
    Swatch {
        name: "Button",
        hex: "#253241",
        rgba: color::AMETHYST_BUTTON,
        note: "Resting neutral action face",
    },
    Swatch {
        name: "Button Hover",
        hex: "#3A4B60",
        rgba: color::AMETHYST_BUTTON_HOVER,
        note: "Hovered slate lift face",
    },
    Swatch {
        name: "Rim",
        hex: "#687288",
        rgba: color::AMETHYST_RIM,
        note: "Inset control and key-cap edges",
    },
    Swatch {
        name: "Socket",
        hex: "#0B101B",
        rgba: color::AMETHYST_SOCKET,
        note: "Slider track and scrollbar rail",
    },
];

const ARENA_SWATCHES: [Swatch; 8] = [
    Swatch {
        name: "Picked Gold",
        hex: "#FFCD60",
        rgba: Palette::DEFAULT.mark_selected,
        note: "Picked card outline",
    },
    Swatch {
        name: "Playable Cyan",
        hex: "#33DCFE",
        rgba: Palette::DEFAULT.mark_eligible,
        note: "Eligible or castable card outline",
    },
    Swatch {
        name: "Friendly Target",
        hex: "#74F088",
        rgba: Palette::DEFAULT.mark_friendly_target,
        note: "Controlled target outline",
    },
    Swatch {
        name: "Hostile Target",
        hex: "#FF5C4A",
        rgba: Palette::DEFAULT.mark_hostile_target,
        note: "Opponent target outline",
    },
    Swatch {
        name: "Stat Raised",
        hex: "#6FE08A",
        rgba: color::STAT_UP,
        note: "Buffed power or toughness on dark surfaces",
    },
    Swatch {
        name: "Stat Lowered",
        hex: "#FF6A5E",
        rgba: color::STAT_DOWN,
        note: "Reduced power or toughness on dark surfaces",
    },
    Swatch {
        name: "Plaque Raised",
        hex: "#0E7A2C",
        rgba: color::STAT_UP_INK,
        note: "Buffed stat on pale P/T plaque",
    },
    Swatch {
        name: "Plaque Star",
        hex: "#1664A5",
        rgba: color::STAT_DEFINED_INK,
        note: "Characteristic-defining stat on P/T plaque",
    },
];

pub(super) fn view(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    let core = CORE_SWATCHES
        .iter()
        .chain(SUPPORTING_SWATCHES.iter())
        .map(swatch_row);

    let materials = [
        material_bar(
            "Panel glass",
            gradient::AMETHYST_PANEL,
            color::AMETHYST_SILVER,
        ),
        material_bar(
            "Action face",
            gradient::AMETHYST_FACE,
            color::AMETHYST_SILVER,
        ),
        material_bar("Primary violet", gradient::PRIMARY, color::PRIMARY_RIM),
        material_bar("Secondary dark", gradient::SECONDARY, color::SECONDARY_RIM),
        material_bar(
            "Checked fill",
            gradient::AMETHYST_CHECKED,
            color::AMETHYST_HEADING,
        ),
        material_bar("Slider rail", gradient::AMETHYST_RAIL, color::AMETHYST_RIM),
        material_bar(
            "Scroll thumb",
            gradient::AMETHYST_SCROLL,
            color::AMETHYST_HEADING,
        ),
        specimen_card([
            text(&words.format(&Msg::screen_amethyst_divider_glint()))
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_HEADING)
                .min_width(0.0),
            amethyst::glint_divider(),
        ]),
    ];

    let arena = std::iter::once(
        help_note(&words.format(&Msg::screen_amethyst_arena_colors_note())).margin([
            space::M,
            0.0,
            space::S,
            0.0,
        ]),
    )
    .chain(ARENA_SWATCHES.iter().map(swatch_row));

    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_palette_summary()),
        ))
        .child(preferences::heading(
            icons::AMETHYST,
            &words.format(&Msg::screen_amethyst_core_palette()),
            core,
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_surfaces()),
            [column()
                .gap(space::M)
                .margin([space::M, 0.0, space::M, 0.0])
                .children(materials)],
        ))
        .child(preferences::heading(
            icons::MONITOR,
            &words.format(&Msg::screen_amethyst_arena_colors()),
            arena,
        ))
}

fn swatch_row(swatch: &Swatch) -> Element {
    let chip = row()
        .width(size::AMETHYST_TARGET)
        .height(size::AMETHYST_CHECK)
        .shrink(0.0)
        .radius(space::S)
        .background(swatch.rgba)
        .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        .box_shadow(shadow::AMETHYST_INSET.to_vec());
    let detail = column()
        .grow(1.0)
        .basis(0.0)
        .min_width(0.0)
        .child(
            row()
                .gap(space::S)
                .align_items(Align::Center)
                .child(
                    text(swatch.name)
                        .style(type_style::AMETHYST_VALUE)
                        .color(color::AMETHYST_TEXT)
                        .grow(1.0)
                        .basis(0.0)
                        .min_width(0.0),
                )
                .child(
                    text(swatch.hex)
                        .style(type_style::AMETHYST_BINDING)
                        .color(color::AMETHYST_HEADING)
                        .shrink(0.0)
                        .fit(true),
                ),
        )
        .child(
            text(swatch.note)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_SILVER)
                .min_width(0.0),
        );
    row()
        .gap(space::M)
        .align_items(Align::Center)
        .shrink(0.0)
        .margin([space::S, 0.0, space::S, 0.0])
        .child(chip)
        .child(detail)
}

fn material_bar(label: &str, fill: Gradient, rim: [u8; 4]) -> Element {
    pad_xy(
        row()
            .min_height(size::AMETHYST_TARGET)
            .align_items(Align::Center)
            .shrink(0.0)
            .radius(size::AMETHYST_FIELD_RADIUS)
            .background_image(vec![fill])
            .border((rim, size::AMETHYST_HAIRLINE))
            .box_shadow(shadow::AMETHYST_FACE.to_vec())
            .child(
                text(label)
                    .style(type_style::AMETHYST_VALUE)
                    .color(color::AMETHYST_TEXT)
                    .min_width(0.0),
            ),
        space::S,
        space::M,
    )
}
