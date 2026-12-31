//! Host version and bundled asset notices. The header and tool buttons stay
//! available while a player scrolls through the credits and licenses.

use super::{Inputs, MenuAction, Page};
use crate::screens::start::menu::Uninstall;
use crate::screens::{Screen, settings, start::Message, tools::note};
use kit_base::tokens::{color, ratio, shadow, space, type_style};
use kit_ui::element::{Action, Align, Element, TextAlign, column, row};
use kit_ui::widgets::amethyst::{
    Card,
    preferences::{heading, link},
};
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
                .style(type_style::SETTINGS_SECTION)
                .drop_shadow(shadow::OPENING_TITLE.to_vec())
                .fit(true),
        )
        .children(input.build.version.map(|serial| {
            note(&words.format(&Msg::screen_version(serial.to_string())))
                .style(type_style::VALUE)
                .color(color::HEADING)
                .fit(true)
        }));
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(release)
        .children(input.build.commit.map(|commit| {
            note(commit)
                .text_align(TextAlign::Center)
                .color(color::HEADING)
        }))
        .child(
            link(
                &words.format(&Msg::screen_privacy_policy()),
                Action::new(Message::Menu(MenuAction::PrivacyPolicy)),
            )
            .align_self(Align::Center),
        )
}

pub(super) fn view(card: Card, input: &Inputs) -> Element {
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
                        .style(type_style::CAPTION),
                )
                .children(packs.iter().map(|pack| note(pack).color(color::HEADING)))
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

pub(super) fn footer(card: Card, input: &Inputs) -> Element {
    card.footer(
        [
            (icons::WRENCH, Page::DeveloperTools),
            (icons::AMETHYST, Page::Amethyst),
        ]
        .map(|(icon, page)| {
            Card::header_button(icon, &input.words.format(&page.title()))
                .on_press(Message::Menu(MenuAction::Visit(page)))
        })
        .into_iter()
        .chain(
            input
                .build
                .uninstall
                .filter(|_| input.column.is_none())
                .map(|uninstall| {
                    card.button(&input.words.format(&Msg::screen_uninstall()))
                        .on_press(Message::Menu(MenuAction::Visit(Page::ConfirmUninstall(
                            uninstall,
                        ))))
                }),
        ),
    )
}

pub(super) fn confirm_uninstall(card: Card, input: &Inputs, uninstall: Uninstall) -> Element {
    let words = input.words;
    card.short_question(
        &words.format(&input.page.title()),
        &words.format(&uninstall.warning()),
        card.button(&words.format(&Msg::prompt_cancel()))
            .on_press(Message::Menu(MenuAction::Back)),
        card.button(&words.format(&Msg::screen_uninstall()))
            .on_press(Message::Menu(MenuAction::Uninstall)),
    )
}

pub(super) fn tools(card: Card, input: &Inputs) -> Element {
    let words = input.words;
    let actions = column()
        .gap(card.height * ratio::ACTION_GAP)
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
            card.action(&words.format(&Page::DeveloperSettings.title()))
                .on_press(Message::Menu(MenuAction::Visit(Page::DeveloperSettings))),
        );
    card.body().gap(space::M).child(actions)
}
