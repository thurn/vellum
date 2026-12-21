//! Light, Motion & Input detail page: live 5:7 card geometry, spring elevation timings,
//! interactive focus-vs-selection demonstration, and Reduce Motion rules.

use super::{Demo, Message, action, help_note, msg, spec_row};
use crate::screens::start::Inputs;
use kit_base::tokens::{color, duration, ratio, size, space};
use kit_ui::element::{Element, column, row};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::{ListOptions, MenuRow, icons, list_with};
use vellum_messages::Msg;

pub(super) fn view(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_motion_summary()),
        ))
        .child(preferences::heading(
            icons::MONITOR,
            &words.format(&Msg::screen_amethyst_geometry()),
            geometry_rows(card, input),
        ))
        .child(preferences::heading(
            icons::AMETHYST,
            &words.format(&Msg::screen_amethyst_lighting()),
            std::iter::once(playground(card, demo, input)).chain(timing_rows()),
        ))
        .child(preferences::heading(
            icons::ACCESSIBILITY,
            &words.format(&Msg::screen_amethyst_focus_section()),
            [focus_demo(demo, input)],
        ))
}

fn geometry_rows(card: Card, input: &Inputs) -> [Element; 8] {
    let words = input.words;
    let current_size = format!("{:.0} × {:.0} pt", card.width, card.height);
    [
        spec_row(
            &words.format(&Msg::screen_amethyst_current_card()),
            &current_size,
        ),
        spec_row(
            "Aspect ratio",
            &format!("5:7 ({:.1})", ratio::AMETHYST_ASPECT),
        ),
        spec_row(
            "Desktop height cap",
            &format!("{:.2}%", ratio::AMETHYST_HEIGHT_CAP * ratio::PERCENT),
        ),
        spec_row(
            "Edge gutters",
            &format!(
                "{:.0} pt portrait · {:.0} pt landscape",
                size::AMETHYST_GUTTER,
                size::AMETHYST_SHORT_GUTTER
            ),
        ),
        spec_row(
            "Min touch target",
            &format!(
                "{:.0} × {:.0} pt",
                size::AMETHYST_TARGET,
                size::AMETHYST_TARGET
            ),
        ),
        spec_row(
            "Row / Button height",
            &format!(
                "{:.0} pt · {:.0} pt",
                size::AMETHYST_ROW,
                card.control_height()
            ),
        ),
        spec_row(
            "Card / Field radius",
            &format!(
                "{:.0} pt · {:.0} pt",
                size::AMETHYST_RADIUS,
                size::AMETHYST_FIELD_RADIUS
            ),
        ),
        spec_row(
            "Surface elevations",
            &format!(
                "{:.0} / {:.0} / {:.0} pt",
                size::AMETHYST_FIELD_DEPTH,
                size::AMETHYST_BUTTON_DEPTH,
                size::AMETHYST_POPUP_DEPTH
            ),
        ),
    ]
}

fn timing_rows() -> [Element; 8] {
    [
        spec_row("Pointer light", "52 ms follow"),
        spec_row("Hover lift", "+1 pt · 120 ms"),
        spec_row("Focus light", "100 ms center"),
        spec_row("Press sink", "-1 pt · 72 ms"),
        spec_row("Release settle", "144 ms"),
        spec_row(
            "Dropdown open / close",
            &format!(
                "{:.0} ms · {:.0} ms",
                duration::AMETHYST_LIST_OPEN,
                duration::AMETHYST_LIST_CLOSE
            ),
        ),
        spec_row("Tick stroke", &format!("{:.0} ms", ratio::AMETHYST_TICK_MS)),
        spec_row("Page exchange", "100 ms out · 60–200 ms in"),
    ]
}

fn playground(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let count = words.format(&Msg::screen_amethyst_pressed_count(i64::from(demo.presses)));
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::S, 0.0])
        .shrink(0.0)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_lighting_note()),
        ))
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .shrink(0.0)
                .child(
                    card.primary_button(&words.format(&Msg::screen_amethyst_test_lift()))
                        .on_press(msg(Message::Press)),
                )
                .child(
                    card.button(&words.format(&Msg::screen_amethyst_test_sink()))
                        .on_press(msg(Message::Press)),
                ),
        )
        .child(help_note(&count).color(color::AMETHYST_HEADING))
}

fn focus_demo(demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let focus_items = [
        ("Saved choice A", 0_u8),
        ("Candidate choice B", 1_u8),
        ("Candidate choice C", 2_u8),
    ]
    .map(|(label, index)| {
        let mut item = MenuRow::new(label);
        item.checked = demo.focus_saved == index;
        item.action = Some(action(Message::FocusOption(index)));
        item
    });
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(&words.format(&Msg::screen_amethyst_focus_note())))
        .child(list_with(
            "Focus vs selection",
            focus_items.iter().map(amethyst::option),
            ListOptions::INLINE,
        ))
        .child(
            help_note(&words.format(&Msg::screen_amethyst_reduce_motion_note()))
                .color(color::AMETHYST_HEADING),
        )
}
