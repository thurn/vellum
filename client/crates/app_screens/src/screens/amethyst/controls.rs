//! Controls detail page: unified button variants (tone, size, width, enabled/disabled, card vs
//! table surface) and interactive specimens for every shared widget.

use super::{
    Demo, Message, SAMPLE_FIELD, action, help_note, msg, specimen_card, table_icon_specimen,
};
use crate::screens::start::Inputs;
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, column, row, text};
use kit_ui::input::PadButton;
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::{
    ButtonStyle, ButtonTone, ButtonWidth, FieldState, MenuRow, button_styled, icons,
};
use vellum_messages::Msg;

const CHOICES: [&str; 4] = ["Enhanced", "Baseline", "Automatic", "Unavailable"];

pub(super) fn view(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    card.body()
        .gap(space::L)
        .child(help_note(
            &words.format(&Msg::screen_amethyst_controls_summary()),
        ))
        .child(preferences::heading(
            icons::CARDS,
            &words.format(&Msg::screen_amethyst_buttons()),
            [buttons_section(card, demo, input)],
        ))
        .child(preferences::heading(
            icons::INFO,
            &words.format(&Msg::screen_amethyst_toggles()),
            toggles_section(card, demo, input),
        ))
        .child(preferences::heading(
            icons::VOLUME,
            &words.format(&Msg::screen_amethyst_dropdowns()),
            dropdown_and_slider(card, demo, input),
        ))
        .child(preferences::heading(
            icons::BOOK,
            &words.format(&Msg::screen_amethyst_fields()),
            fields_section(demo, input),
        ))
        .child(preferences::heading(
            icons::KEYBOARD,
            &words.format(&Msg::screen_amethyst_bindings()),
            [bindings_section(demo, input)],
        ))
        .child(preferences::heading(
            icons::AMETHYST,
            &words.format(&Msg::screen_amethyst_chrome()),
            [chrome_section(card, input)],
        ))
}

fn buttons_section(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let primary_label = words.format(&Msg::screen_amethyst_primary_action());
    let secondary_label = words.format(&Msg::screen_amethyst_secondary_action());
    let ghost_label = "Ghost";
    let main_label = words.format(&Msg::screen_amethyst_main_action());
    let primary_disabled = words.format(&Msg::screen_amethyst_disabled_variant(
        primary_label.clone(),
    ));
    let secondary_disabled = words.format(&Msg::screen_amethyst_disabled_variant(
        secondary_label.clone(),
    ));
    let ghost_disabled = words.format(&Msg::screen_amethyst_disabled_variant(
        ghost_label.to_owned(),
    ));
    let main_disabled = words.format(&Msg::screen_amethyst_disabled_variant(main_label.clone()));
    let count = words.format(&Msg::screen_amethyst_pressed_count(i64::from(demo.presses)));
    let variant_label = |label: &str| {
        text(label)
            .style(type_style::VALUE)
            .color(color::SILVER)
            .min_width(0.0)
    };
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(help_note(&count).color(color::HEADING))
        .child(variant_label(
            "Compact · Intrinsic · Card surface (7 pt radius)",
        ))
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .shrink(0.0)
                .child(
                    card.primary_button(&primary_label)
                        .on_press(msg(Message::Press)),
                )
                .child(card.primary_button(&primary_disabled).enabled(false)),
        )
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .shrink(0.0)
                .child(card.button(&secondary_label).on_press(msg(Message::Press)))
                .child(card.button(&secondary_disabled).enabled(false)),
        )
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .shrink(0.0)
                .child(
                    button_styled(
                        ghost_label,
                        ButtonStyle::compact(ButtonTone::Ghost, ButtonWidth::Intrinsic),
                    )
                    .surface(MenuSurface::Button)
                    .min_height(card.control_height())
                    .on_press(msg(Message::Press)),
                )
                .child(
                    button_styled(
                        &ghost_disabled,
                        ButtonStyle::compact(ButtonTone::Ghost, ButtonWidth::Intrinsic),
                    )
                    .surface(MenuSurface::Button)
                    .min_height(card.control_height())
                    .enabled(false),
                ),
        )
        .child(variant_label("Standard · Intrinsic · Card surface"))
        .child(standard_button_rows(true))
        .child(variant_label("Standard · Intrinsic · Table surface"))
        .child(standard_button_rows(false))
        .child(variant_label("Full width · Card surface"))
        .child(card.navigation(&main_label).on_press(msg(Message::Press)))
        .child(card.navigation(&main_disabled).enabled(false))
        .child(segmented_row(
            card,
            demo,
            &words.format(&Msg::screen_amethyst_segmented()),
        ))
}

fn standard_button_rows(on_card: bool) -> Element {
    let (primary_label, secondary_label) = if on_card {
        ("Primary Std", "Secondary Std")
    } else {
        ("Primary Table", "Secondary Table")
    };
    let mut primary_btn =
        button_styled(primary_label, ButtonStyle::PRIMARY).on_press(msg(Message::Press));
    let mut secondary_btn =
        button_styled(secondary_label, ButtonStyle::SECONDARY).on_press(msg(Message::Press));
    if on_card {
        primary_btn = primary_btn.surface(MenuSurface::Button);
        secondary_btn = secondary_btn.surface(MenuSurface::Button);
    }
    row()
        .wrap(true)
        .gap(space::M)
        .shrink(0.0)
        .child(primary_btn)
        .child(secondary_btn)
}

fn toggles_section(card: Card, demo: &Demo, input: &Inputs) -> [Element; 3] {
    let words = input.words;
    let toggle_primary = card.preference_toggle(
        &words.format(&Msg::screen_amethyst_toggle_on()),
        demo.toggle_primary,
        Some(preferences::Help {
            action: action(Message::ToggleInfo),
            words: words.format(&Msg::screen_amethyst_toggle_help()),
            open: demo.info_open,
            more: None,
        }),
        action(Message::TogglePrimary),
    );
    let toggle_secondary = card.preference_toggle(
        &words.format(&Msg::screen_amethyst_toggle_off()),
        demo.toggle_secondary,
        None,
        action(Message::ToggleSecondary),
    );
    let tick_specimen = row()
        .gap(space::L)
        .align_items(Align::Center)
        .margin([space::S, 0.0, space::S, 0.0])
        .shrink(0.0)
        .child(
            text(&words.format(&Msg::screen_amethyst_tick_marks()))
                .style(type_style::VALUE)
                .color(color::SILVER)
                .grow(1.0)
                .basis(0.0)
                .min_width(0.0),
        )
        .child(amethyst::tick_mark(true).name("checked mark"))
        .child(amethyst::tick_mark(false).name("unchecked mark"));
    [toggle_primary, toggle_secondary, tick_specimen]
}

fn dropdown_and_slider(card: Card, demo: &Demo, input: &Inputs) -> [Element; 2] {
    let words = input.words;
    let unavailable = words.format(&Msg::screen_amethyst_choice_unavailable());
    let rows: Vec<MenuRow> = CHOICES
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let mut item = MenuRow::new(if index == 3 { &unavailable } else { label });
            item.checked = index == demo.dropdown_choice;
            item.enabled = index != 3;
            if item.enabled {
                item.action = Some(action(Message::ChooseOption(index)));
            }
            item
        })
        .collect();
    let chosen = CHOICES
        .get(demo.dropdown_choice)
        .copied()
        .unwrap_or(CHOICES[0]);
    let dropdown = card.preference_dropdown(
        &words.format(&Msg::screen_amethyst_choice()),
        chosen,
        demo.dropdown_open.then_some(rows.as_slice()),
        action(Message::ToggleDropdown),
        None,
        1.0,
    );
    let slider = card.volume(
        &words.format(&Msg::screen_amethyst_level()),
        demo.slider_level,
        &format!("{}%", demo.slider_level),
        action(Message::Level(demo.slider_level)),
    );
    [dropdown, slider]
}

fn fields_section(demo: &Demo, input: &Inputs) -> [Element; 2] {
    let words = input.words;
    let field_state = FieldState {
        placeholder: words.format(&Msg::screen_amethyst_field_placeholder()),
        ..input.fields.get(SAMPLE_FIELD)
    };
    let field_row = column()
        .gap(space::S)
        .margin([space::M, 0.0, space::S, 0.0])
        .shrink(0.0)
        .child(
            text(&words.format(&Msg::screen_amethyst_field_label()))
                .style(type_style::CAPTION)
                .color(color::TEXT)
                .min_width(0.0),
        )
        .child(amethyst::text_field(SAMPLE_FIELD, &field_state));
    let disclosure = column()
        .gap(space::S)
        .shrink(0.0)
        .child(
            preferences::group(
                &words.format(&Msg::screen_amethyst_disclosure()),
                demo.disclosure_open,
            )
            .on_press(msg(Message::ToggleDisclosure)),
        )
        .children(demo.disclosure_open.then(|| {
            help_note(&words.format(&Msg::screen_amethyst_disclosure_note()))
                .margin([0.0, space::M, space::S, space::M])
                .color(color::HEADING)
        }));
    [field_row, disclosure]
}

fn bindings_section(demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(binding_pair(
            &words.format(&Msg::screen_amethyst_binding_idle()),
            amethyst::binding("Sample key cap", "Space", demo.binding_active)
                .on_press(msg(Message::ToggleBinding)),
            amethyst::binding_icon(
                "Sample controller cap",
                icons::pad_icon(PadButton::South),
                "South button",
                demo.binding_active,
            )
            .on_press(msg(Message::ToggleBinding)),
        ))
        .child(binding_pair(
            &words.format(&Msg::screen_amethyst_binding_active()),
            amethyst::binding("Active key cap", "Esc", !demo.binding_active)
                .on_press(msg(Message::ToggleBinding)),
            amethyst::binding_icon(
                "Active controller cap",
                icons::pad_icon(PadButton::East),
                "East button",
                !demo.binding_active,
            )
            .on_press(msg(Message::ToggleBinding)),
        ))
}

fn chrome_section(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    column()
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .shrink(0.0)
        .child(
            row()
                .wrap(true)
                .gap(space::M)
                .align_items(Align::Center)
                .shrink(0.0)
                .child(Card::header_mark(icons::AMETHYST))
                .child(Card::header_mark(icons::WRENCH))
                .child(Card::close_mark())
                .child(
                    amethyst::icon(icons::EXIT, "Sample exit icon").on_press(msg(Message::Press)),
                )
                .child(table_icon_specimen(
                    icons::GEAR,
                    "Sample gear icon button",
                    msg(Message::Press),
                )),
        )
        .child(specimen_card([
            help_note(&words.format(&Msg::screen_amethyst_dialog_note())),
            row()
                .wrap(true)
                .gap(space::M)
                .justify_content(Justify::Center)
                .shrink(0.0)
                .child(
                    card.button(&words.format(&Msg::screen_back()))
                        .on_press(msg(Message::Press)),
                )
                .child(
                    card.primary_button(&words.format(&Msg::screen_amethyst_submit()))
                        .on_press(msg(Message::Press)),
                ),
        ]))
        .child(specimen_card([help_note(
            &words.format(&Msg::screen_amethyst_notice_sample()),
        )
        .color(color::HEADING)]))
}

fn segmented_row(card: Card, demo: &Demo, label: &str) -> Element {
    let options = row()
        .gap(space::S)
        .shrink(0.0)
        .children((1_u8..=3).map(|value| {
            let selected = demo.segment == value;
            let base = card
                .action(&value.to_string())
                .style(type_style::CAPTION)
                .height(size::TARGET)
                .padding(space::S)
                .selected(selected)
                .grow(1.0)
                .basis(0.0)
                .on_press(msg(Message::Segment(value)));
            if selected {
                base.background_image(vec![gradient::CHECKED])
                    .border((color::HEADING, size::HAIRLINE))
                    .box_shadow(shadow::LIT.to_vec())
            } else {
                base
            }
        }));
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(
            text(label)
                .style(type_style::VALUE)
                .color(color::SILVER)
                .min_width(0.0),
        )
        .child(options)
}

fn binding_pair(label: &str, key: Element, pad: Element) -> Element {
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(
            text(label)
                .style(type_style::VALUE)
                .color(color::SILVER)
                .min_width(0.0),
        )
        .child(
            row()
                .gap(space::S)
                .shrink(0.0)
                .child(key.grow(1.0).basis(0.0))
                .child(pad.grow(1.0).basis(0.0)),
        )
}
