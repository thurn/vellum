//! In-Game Controls detail page: action dock buttons, pass-on disc, table icon buttons, modal
//! game menu structure, prompt pills, and Arena stat/badge plaques.

use super::{Demo, Message, help_note, msg, pad_xy, specimen_card, table_icon_specimen};
use crate::screens::start::Inputs;
use kit_base::paint::MenuSurface;
use kit_base::tokens::{badge, color, gradient, shadow, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, TextAlign, column, row, text};
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::{button, captioned, dock_sized, icons, pass_on, primary};
use vellum_messages::Msg;

pub(super) fn view(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_in_game_summary()),
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_action_dock()),
            [dock_section(demo, input)],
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
}

fn dock_section(demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let submit = words.format(&Msg::screen_amethyst_submit());
    let cancel = words.format(&Msg::screen_amethyst_cancel());
    let submit_disabled = words.format(&Msg::screen_amethyst_disabled_variant(submit.clone()));
    let cancel_disabled = words.format(&Msg::screen_amethyst_disabled_variant(cancel.clone()));
    let count = words.format(&Msg::screen_amethyst_pressed_count(i64::from(demo.presses)));
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(&words.format(&Msg::screen_amethyst_dock_note())))
        .child(help_note(&count).color(color::AMETHYST_HEADING))
        .child(captioned(
            dock_sized(
                primary(&submit)
                    .surface(MenuSurface::Button)
                    .on_press(msg(Message::Press)),
            ),
            "Space · Pass Priority",
        ))
        .child(dock_sized(
            button(&cancel)
                .surface(MenuSurface::Button)
                .on_press(msg(Message::Press)),
        ))
        .child(dock_sized(
            primary(&submit_disabled)
                .surface(MenuSurface::Button)
                .enabled(false),
        ))
        .child(dock_sized(
            button(&cancel_disabled)
                .surface(MenuSurface::Button)
                .enabled(false),
        ))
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
                    help_note("48 pt pass-on disc beside the turn button")
                        .color(color::AMETHYST_SILVER)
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
        color::AMETHYST_GLOW
    } else {
        color::AMETHYST_HEADING
    });
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(
            help_note(
                "44 pt dark glass discs with a faint rim; Full Control toggles active state.",
            )
            .color(color::AMETHYST_SILVER),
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
                .style(type_style::AMETHYST_SECTION)
                .color(color::AMETHYST_TEXT)
                .text_align(TextAlign::Center)
                .fit(true),
            preferences::rule(),
            help_note("1. Return to Game · 2. Settings · 3. Log / Bug (phone) · 4. Concede")
                .text_align(TextAlign::Center),
            text(sample_commit)
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_SILVER)
                .text_align(TextAlign::Center),
        ]))
        .child(pad_xy(
            row()
                .min_height(size::AMETHYST_TARGET)
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .shrink(0.0)
                .radius(size::AMETHYST_FIELD_RADIUS)
                .background_image(vec![gradient::TURN_BANNER_BAND])
                .border((color::AMETHYST_RIM, size::AMETHYST_HAIRLINE))
                .child(
                    text(&words.format(&Msg::screen_amethyst_your_turn()))
                        .style(type_style::AMETHYST_SECTION)
                        .color(color::TURN_BANNER_TITLE)
                        .fit(true),
                ),
            space::S,
            space::L,
        ))
        .child(pad_xy(
            row()
                .radius(size::AMETHYST_TARGET / 2.0)
                .background(color::AMETHYST_PANEL)
                .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
                .box_shadow(shadow::AMETHYST_FACE.to_vec())
                .align_self(Align::Center)
                .shrink(0.0)
                .child(
                    text(&words.format(&Msg::screen_amethyst_scry_pill()))
                        .style(type_style::PILL)
                        .color(color::AMETHYST_TEXT)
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

fn plaque(label: &str, fill: [u8; 4], ink: [u8; 4]) -> Element {
    pad_xy(
        row()
            .radius(space::S)
            .background(fill)
            .border((badge::PLAQUE_BORDER, size::AMETHYST_HAIRLINE))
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
            .radius(size::AMETHYST_TARGET / 2.0)
            .background(badge::COUNTER_DISC)
            .border((badge::COUNTER_DISC_RIM, size::AMETHYST_HAIRLINE))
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
            .border((badge::COUNT_BORDER, size::AMETHYST_HAIRLINE))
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
            .border((badge::COPY_BORDER, size::AMETHYST_HAIRLINE))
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
