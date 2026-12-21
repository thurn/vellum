//! Table HUD detail page: table-specific controls and indicators (pass-on disc, table icon
//! buttons, modal game menu structure, turn banner, scry pill, stat/badge plaques, and preserved
//! Arena gameplay colors). Standard button variants live on the Controls page.

use super::{Demo, Message, help_note, msg, pad_xy, specimen_card, table_icon_specimen};
use crate::screens::start::Inputs;
use kit_base::paint::MenuSurface;
use kit_base::palette::Palette;
use kit_base::tokens::{badge, color, gradient, shadow, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, TextAlign, column, row, text};
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::{icons, pass_on};
use vellum_messages::Msg;

pub(super) fn view(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_in_game_summary()),
        ))
        .child(preferences::heading(
            icons::PASS_ON,
            &words.format(&Msg::screen_amethyst_pass_on()),
            [pass_on_section(demo, input)],
        ))
        .child(preferences::heading(
            icons::GEAR,
            &words.format(&Msg::screen_amethyst_table_icons()),
            [icon_buttons_section(demo)],
        ))
        .child(preferences::heading(
            icons::MENU,
            &words.format(&Msg::screen_amethyst_game_menu()),
            [game_menu_section(input)],
        ))
        .child(preferences::heading(
            icons::SHIELD,
            &words.format(&Msg::screen_amethyst_stat_plaques()),
            [plaques_section()],
        ))
        .child(preferences::heading(
            icons::MONITOR,
            &words.format(&Msg::screen_amethyst_arena_colors()),
            [arena_colors_section(input)],
        ))
}

fn pass_on_section(demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let count = words.format(&Msg::screen_amethyst_pressed_count(i64::from(demo.presses)));
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(&count).color(color::HEADING))
        .child(
            row()
                .gap(space::M)
                .align_items(Align::Center)
                .shrink(0.0)
                .child(
                    pass_on(
                        &words.format(&Msg::screen_amethyst_pass_on()),
                        size::BUTTON_HEIGHT,
                    )
                    .surface(MenuSurface::Button)
                    .on_press(msg(Message::Press)),
                )
                .child(
                    help_note(
                        "48 pt pass-on disc beside the turn button; glyph shifts 1.5 pt right",
                    )
                    .color(color::SILVER)
                    .grow(1.0)
                    .basis(0.0),
                ),
        )
}

fn icon_buttons_section(demo: &Demo) -> Element {
    let full_control = table_icon_specimen(
        icons::FULL_CONTROL,
        "Sample full control",
        msg(Message::ToggleFullControl),
    )
    .selected(demo.full_control)
    .color(if demo.full_control {
        color::GLOW
    } else {
        color::HEADING
    });
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(
            help_note(
                "44 pt dark glass discs with a faint rim; Full Control toggles active state.",
            )
            .color(color::SILVER),
        )
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .align_items(Align::Center)
                .shrink(0.0)
                .child(table_icon_specimen(
                    icons::GEAR,
                    "Sample gear icon",
                    msg(Message::Press),
                ))
                .child(table_icon_specimen(
                    icons::BUG,
                    "Sample bug icon",
                    msg(Message::Press),
                ))
                .child(table_icon_specimen(
                    icons::UNDO,
                    "Sample undo icon",
                    msg(Message::Press),
                ))
                .child(table_icon_specimen(
                    icons::LOG,
                    "Sample log icon",
                    msg(Message::Press),
                ))
                .child(full_control)
                .child(table_icon_specimen(
                    icons::MENU,
                    "Sample menu icon",
                    msg(Message::Press),
                )),
        )
}

fn game_menu_section(input: &Inputs) -> Element {
    let words = input.words;
    let sample_commit = "8fb0dce";
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_game_menu_note()),
        ))
        .child(specimen_card([
            text(&words.format(&Msg::screen_menu()))
                .style(type_style::SECTION)
                .color(color::TEXT)
                .text_align(TextAlign::Center)
                .fit(true),
            preferences::rule(),
            help_note("1. Return to Game · 2. Settings · 3. Log / Bug (phone) · 4. Concede")
                .text_align(TextAlign::Center),
            text(sample_commit)
                .style(type_style::BINDING)
                .color(color::SILVER)
                .text_align(TextAlign::Center),
        ]))
        .child(pad_xy(
            row()
                .min_height(size::TARGET)
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .shrink(0.0)
                .radius(size::FIELD_RADIUS)
                .background_image(vec![gradient::TURN_BANNER_BAND])
                .border((color::RIM, size::HAIRLINE))
                .child(
                    text(&words.format(&Msg::screen_amethyst_your_turn()))
                        .style(type_style::SECTION)
                        .color(color::TURN_BANNER_TITLE)
                        .fit(true),
                ),
            space::S,
            space::L,
        ))
        .child(pad_xy(
            row()
                .radius(size::TARGET / 2.0)
                .background(color::CARD_PANEL)
                .border((color::SILVER, size::HAIRLINE))
                .box_shadow(shadow::FACE.to_vec())
                .align_self(Align::Center)
                .shrink(0.0)
                .child(
                    text(&words.format(&Msg::screen_amethyst_scry_pill()))
                        .style(type_style::PILL)
                        .color(color::TEXT)
                        .fit(true),
                ),
            space::S,
            space::M,
        ))
}

fn plaques_section() -> Element {
    row()
        .wrap(true)
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .align_items(Align::Center)
        .shrink(0.0)
        .child(plaque("3/3", badge::PLAQUE_GREEN, badge::PLAQUE_INK))
        .child(plaque("5/4", badge::PLAQUE_WHITE, color::STAT_UP_INK))
        .child(plaque("1/2", badge::PLAQUE_RED, color::STAT_DOWN_INK))
        .child(plaque("*/*", badge::PLAQUE_BLUE, color::STAT_DEFINED_INK))
        .child(counter_disc("+1/+1", color::STAT_UP))
        .child(counter_disc("-1/-1", color::STAT_DOWN))
        .child(count_badge("42"))
        .child(copy_badge("Copy"))
}

fn arena_colors_section(input: &Inputs) -> Element {
    let words = input.words;
    let chip = |label: &str, rgba: [u8; 4]| {
        row()
            .gap(space::S)
            .align_items(Align::Center)
            .shrink(0.0)
            .child(
                row()
                    .width(size::CHECK)
                    .height(size::CHECK)
                    .shrink(0.0)
                    .radius(space::S)
                    .background(rgba)
                    .border((color::SILVER, size::HAIRLINE)),
            )
            .child(
                text(label)
                    .style(type_style::BINDING)
                    .color(color::TEXT)
                    .fit(true),
            )
    };
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_arena_colors_note()),
        ))
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .shrink(0.0)
                .child(chip("Picked", Palette::DEFAULT.mark_selected))
                .child(chip("Eligible", Palette::DEFAULT.mark_eligible))
                .child(chip("Friendly", Palette::DEFAULT.mark_friendly_target))
                .child(chip("Hostile", Palette::DEFAULT.mark_hostile_target)),
        )
        .child(
            help_note("Turn glows on life orbs and spell/damage effects also stay Arena colors.")
                .color(color::SILVER),
        )
}

fn plaque(label: &str, fill: [u8; 4], ink: [u8; 4]) -> Element {
    pad_xy(
        row()
            .radius(space::S)
            .background(fill)
            .border((badge::PLAQUE_BORDER, size::HAIRLINE))
            .shrink(0.0)
            .child(
                text(label)
                    .style(type_style::BADGE_NUMERAL)
                    .color(ink)
                    .fit(true),
            ),
        space::S,
        space::M,
    )
}

fn counter_disc(label: &str, ink: [u8; 4]) -> Element {
    pad_xy(
        row()
            .radius(size::TARGET / 2.0)
            .background(badge::COUNTER_DISC)
            .border((badge::COUNTER_DISC_RIM, size::HAIRLINE))
            .shrink(0.0)
            .child(
                text(label)
                    .style(type_style::BADGE_NUMERAL)
                    .color(ink)
                    .fit(true),
            ),
        space::S,
        space::M,
    )
}

fn count_badge(label: &str) -> Element {
    pad_xy(
        row()
            .radius(space::S)
            .background(badge::COUNT)
            .border((badge::COUNT_BORDER, size::HAIRLINE))
            .shrink(0.0)
            .child(
                text(label)
                    .style(type_style::BADGE_NUMERAL)
                    .color(badge::COUNT_INK)
                    .fit(true),
            ),
        space::S,
        space::M,
    )
}

fn copy_badge(label: &str) -> Element {
    pad_xy(
        row()
            .radius(space::S)
            .background(badge::COPY)
            .border((badge::COPY_BORDER, size::HAIRLINE))
            .shrink(0.0)
            .child(
                text(label)
                    .style(type_style::BADGE_LABEL)
                    .color(badge::COPY_INK)
                    .fit(true),
            ),
        space::S,
        space::M,
    )
}
