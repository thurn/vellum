//! Host version and bundled asset notices. The fixed header stays available
//! while a player scrolls past the audio credits to the other licenses.

use super::Inputs;
use crate::screens::{Screen, bug_report, settings, start::Message, tools::note};
use kit_base::tokens::{color, ratio, shadow, space, type_style};
use kit_ui::element::{Align, Element, TextAlign, column, row};
use kit_ui::widgets::amethyst::{Card, preferences::heading};
use kit_ui::widgets::icons;
use vellum_messages::Msg;

fn build(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    let release = if card.stacked() {
        column().gap(space::S)
    } else {
        row().gap(space::M)
    };
    let release = release
        .align_self(Align::Center)
        .align_items(Align::Center)
        .child(
            note(&words.format(&Msg::screen_vellum()))
                .style(type_style::AMETHYST_SETTINGS_SECTION)
                .drop_shadow(shadow::OPENING_TITLE.to_vec())
                .fit(true),
        )
        .children(input.build.version.map(|serial| {
            note(&words.format(&Msg::screen_version(serial.to_string())))
                .style(type_style::AMETHYST_VALUE)
                .color(color::AMETHYST_HEADING)
                .fit(true)
        }));
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(release)
        .children(input.build.commit.map(|commit| {
            note(commit)
                .text_align(TextAlign::Center)
                .color(color::AMETHYST_HEADING)
        }))
}

pub(super) fn view(card: Card, input: &Inputs, directory: Element) -> Element {
    let words = input.words;
    let credits = settings::CREDITS
        .iter()
        .map(|&(author, license, kinds, packs)| {
            column()
                .shrink(0.0)
                .margin([space::M, 0.0, space::M, 0.0])
                .gap(space::S)
                .child(
                    note(&words.format(&Msg::screen_credit_heading(kinds, author, license)))
                        .style(type_style::AMETHYST_CAPTION),
                )
                .children(
                    packs
                        .iter()
                        .map(|pack| note(pack).color(color::AMETHYST_HEADING)),
                )
        });
    let notices = [
        Msg::screen_about_source(env!("CARGO_PKG_LICENSE")),
        Msg::screen_about_fonts(),
        Msg::screen_about_symbols(),
        Msg::screen_about_icons(),
    ];
    card.body()
        .gap(space::L)
        .child(build(card, input))
        .child(directory)
        .child(heading(
            icons::VOLUME,
            &words.format(&Msg::screen_about_credits()),
            credits,
        ))
        .child(heading(
            icons::BOOK,
            &words.format(&Msg::screen_about_licenses()),
            notices
                .iter()
                .map(|notice| note(&words.format(notice)).margin([space::M, 0.0, space::M, 0.0])),
        ))
}

pub(super) fn tools(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    let actions = column()
        .gap(card.height * ratio::AMETHYST_ACTION_GAP)
        .shrink(0.0)
        .child(
            card.action(&words.format(&Msg::screen_gallery()))
                .on_press(Message::Open(Screen::Gallery)),
        )
        .children(input.has_recordings.then(|| {
            card.action(&words.format(&Msg::screen_testing()))
                .on_press(Message::Open(Screen::Testing))
        }))
        .child(
            card.action(&words.format(&Msg::screen_export_bug_reports()))
                .on_press(bug_report::Message::Export),
        );
    card.body()
        .gap(space::M)
        .child(column().grow(1.0))
        .child(actions)
        .child(
            note(&words.format(&Msg::screen_export_bug_reports_tip()))
                .text_align(TextAlign::Center)
                .color(color::AMETHYST_HEADING),
        )
        .child(column().grow(1.0))
}
