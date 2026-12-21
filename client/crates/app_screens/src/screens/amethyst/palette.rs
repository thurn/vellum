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
        rgba: color::CARD_PANEL,
        note: "Dark ink-blue glass surface",
    },
    Swatch {
        name: "Field",
        hex: "#303849",
        rgba: color::FIELD,
        note: "Neutral fields and raised faces",
    },
    Swatch {
        name: "Selection",
        hex: "#38256C",
        rgba: color::SELECTION,
        note: "Selected values and checked boxes",
    },
    Swatch {
        name: "Glow",
        hex: "#9775FF",
        rgba: color::GLOW,
        note: "Active rim, spill, and nearby motes",
    },
    Swatch {
        name: "Heading",
        hex: "#D6C5FF",
        rgba: color::HEADING,
        note: "Section headings and line icons",
    },
    Swatch {
        name: "Text",
        hex: "#F4F2FA",
        rgba: color::TEXT,
        note: "Primary near-white text",
    },
];

const SUPPORTING_SWATCHES: [Swatch; 5] = [
    Swatch {
        name: "Silver",
        hex: "#969DB6",
        rgba: color::SILVER,
        note: "Structural hairlines and borders",
    },
    Swatch {
        name: "Secondary",
        hex: "#101520",
        rgba: color::SECONDARY,
        note: "Unified resting secondary button face",
    },
    Swatch {
        name: "Button Hover",
        hex: "#3A4B60",
        rgba: color::BUTTON_HOVER,
        note: "Hovered slate lift face",
    },
    Swatch {
        name: "Rim",
        hex: "#687288",
        rgba: color::RIM,
        note: "Inset control and key-cap edges",
    },
    Swatch {
        name: "Socket",
        hex: "#0B101B",
        rgba: color::SOCKET,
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
        material_bar("Panel glass", gradient::PANEL, color::SILVER),
        material_bar("Action face", gradient::FACE, color::SILVER),
        material_bar(
            "Primary (gradient::PRIMARY)",
            gradient::PRIMARY,
            color::PRIMARY_RIM,
        ),
        material_bar(
            "Secondary (gradient::SECONDARY)",
            gradient::SECONDARY,
            color::SILVER,
        ),
        material_bar("Checked fill", gradient::CHECKED, color::HEADING),
        material_bar("Slider rail", gradient::RAIL, color::RIM),
        material_bar("Scroll thumb", gradient::SCROLL, color::HEADING),
        specimen_card([
            text(&words.format(&Msg::screen_amethyst_divider_glint()))
                .style(type_style::BINDING)
                .color(color::HEADING)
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
        .width(size::TARGET)
        .height(size::CHECK)
        .shrink(0.0)
        .radius(space::S)
        .background(swatch.rgba)
        .border((color::SILVER, size::HAIRLINE))
        .box_shadow(shadow::INSET.to_vec());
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
                        .style(type_style::VALUE)
                        .color(color::TEXT)
                        .grow(1.0)
                        .basis(0.0)
                        .min_width(0.0),
                )
                .child(
                    text(swatch.hex)
                        .style(type_style::BINDING)
                        .color(color::HEADING)
                        .shrink(0.0)
                        .fit(true),
                ),
        )
        .child(
            text(swatch.note)
                .style(type_style::HELP)
                .color(color::SILVER)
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
            .min_height(size::TARGET)
            .align_items(Align::Center)
            .shrink(0.0)
            .radius(size::FIELD_RADIUS)
            .background_image(vec![fill])
            .border((rim, size::HAIRLINE))
            .box_shadow(shadow::FACE.to_vec())
            .child(
                text(label)
                    .style(type_style::VALUE)
                    .color(color::TEXT)
                    .min_width(0.0),
            ),
        space::S,
        space::M,
    )
}
