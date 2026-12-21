//! The Propose Shortcut modal: an Amethyst card over the table, as the game menu's, that the
//! "Shortcut" button opens. Its body lists every offer the priority makes, with the card's name
//! and what one iteration does, and under the selected one its configuration: a list for each
//! of the offer's options, whose alternatives that don't reach the outcome are disabled, a
//! dropdown of opponents in a game of more than two, and the count a `Times` offer runs, or
//! "Until you win". Its footer holds "Cancel" and "Propose". The body scrolls when the offers
//! and options overflow it.

use kit_base::data::profiles::SizeClass;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Action, Align, Element, LayerDepth, column, row, text};
use kit_ui::widgets::amethyst::{self, Card};
use kit_ui::widgets::{ListOptions, MenuRow, button, icon_button, icons, list_with};
use vellum_messages::Msg;
use vellum_protocol::protocol::{ShortcutOffer, ShortcutRun, Side, Status};

use super::Message;
use crate::hud::HudIn;
use crate::prompts::router::{Proposing, ShortcutMessage};

/// The name of the card's root, which the client's tests and the autoplay lists know it by.
pub const NAME: &str = "propose shortcut";

pub(super) fn press(message: ShortcutMessage) -> Message {
    Message::Shortcut(message)
}

/// The modal over the table: the Propose Shortcut modal while it is open over the priority the
/// view's decision is, or the responder's while another player's proposal is asked. The client
/// puts it among the screen's top-level children, where a modal takes every press.
#[must_use]
pub fn modal(input: &HudIn) -> Option<Element> {
    match input.view.map(|view| &view.status) {
        Some(Status::Proposed { proposal }) => Some(super::respond::modal(proposal, input)),
        _ => proposer(input),
    }
}

fn proposer(input: &HudIn) -> Option<Element> {
    let proposing = input.proposing?;
    let Some(Status::Deciding { decision }) = input.view.map(|view| &view.status) else {
        return None;
    };
    let offers = &decision.shortcuts;
    let offer = offers.get(proposing.selected)?;
    if decision.id != proposing.decision {
        return None;
    }
    let words = input.words;
    let card = Card::fit(
        input.window,
        input.profile.size_class() == SizeClass::Compact,
    );
    let close = Card::header_button(icons::CLOSE, &words.format(&Msg::screen_close()))
        .on_press(press(ShortcutMessage::Cancel));
    let mut body = card.body().gap(space::M);
    for (index, shown) in offers.iter().enumerate() {
        let selected = index == proposing.selected;
        body = body.child(offer_row(shown, index, selected));
        if selected {
            body = body.children(configuration(card, offer, proposing, input));
        }
    }
    let footer = card.footer([
        card.button(&words.format(&Msg::prompt_cancel()))
            .on_press(press(ShortcutMessage::Cancel)),
        card.button(&words.format(&Msg::hud_shortcut_propose()))
            .on_press(press(ShortcutMessage::Propose)),
    ]);
    let title = words.format(&Msg::hud_shortcut_propose_title());
    let mut root = card
        .assemble_named(NAME, card.header(&title, close), body, Some(footer))
        .background(color::BACKDROP)
        .modal()
        .holds_focus();
    root.layer_depth = LayerDepth::Foreground;
    Some(root)
}

/// An offer's row: the card's name, selectable, over what one iteration does.
fn offer_row(offer: &ShortcutOffer, index: usize, selected: bool) -> Element {
    let select = ShortcutMessage::Select(u16::try_from(index).unwrap_or(u16::MAX));
    let name = amethyst::option(&MenuRow {
        label: offer.card.clone(),
        checked: selected,
        enabled: true,
        action: Some(Action::new(press(select))),
        ..MenuRow::new("")
    });
    column()
        .gap(space::S)
        .child(name)
        .children((!offer.summary.is_empty()).then(|| {
            text(&offer.summary)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_SILVER)
                .shrink(0.0)
        }))
}

/// What the selected offer asks before it is proposed: its options, its opponent and its count.
fn configuration(
    card: Card,
    offer: &ShortcutOffer,
    proposing: &Proposing,
    input: &HudIn,
) -> Vec<Element> {
    let words = input.words;
    let mut shown = Vec::new();
    for (index, option) in offer.options.iter().enumerate() {
        let option_index = u8::try_from(index).unwrap_or(u8::MAX);
        let picked = proposing.picks.get(index).copied().unwrap_or(0);
        let rows: Vec<MenuRow> = (option.alternatives.iter().enumerate())
            .map(|(alternative, view)| {
                let alternative = u8::try_from(alternative).unwrap_or(u8::MAX);
                let pick = ShortcutMessage::Pick {
                    option: option_index,
                    alternative,
                };
                MenuRow {
                    label: view.label.clone(),
                    checked: alternative == picked,
                    enabled: view.works,
                    action: view.works.then(|| Action::new(press(pick))),
                    ..MenuRow::new("")
                }
            })
            .collect();
        shown.push(
            column()
                .gap(space::S)
                .child(heading(&option.label))
                .child(list_with(
                    &option.label,
                    rows.iter().map(amethyst::option),
                    ListOptions::INLINE,
                )),
        );
    }
    if !offer.opponents.is_empty() {
        let names: Vec<String> = (offer.opponents.iter())
            .map(|side| side_name(*side, words))
            .collect();
        let chosen = usize::from(proposing.opponent);
        let rows: Vec<MenuRow> = (names.iter().enumerate())
            .map(|(index, name)| MenuRow {
                label: name.clone(),
                checked: index == chosen,
                enabled: true,
                action: Some(Action::new(press(ShortcutMessage::Opponent(
                    u8::try_from(index).unwrap_or(u8::MAX),
                )))),
                ..MenuRow::new("")
            })
            .collect();
        let label = words.format(&Msg::hud_shortcut_opponent());
        shown.push(
            column()
                .gap(space::S)
                .child(heading(&label))
                .child(card.dropdown(
                    &label,
                    names.get(chosen).map_or("", String::as_str),
                    proposing.choosing_opponent.then_some(rows.as_slice()),
                    Action::new(press(ShortcutMessage::ToggleOpponents)),
                )),
        );
    }
    shown.push(match offer.outcome {
        ShortcutRun::Win => heading(&words.format(&Msg::hud_shortcut_until_win())),
        ShortcutRun::Times { max, .. } => column()
            .gap(space::S)
            .align_items(Align::Center)
            .child(heading(&words.format(&Msg::hud_shortcut_times())))
            .child(stepper(proposing.count, max, input, ShortcutMessage::Step)),
    });
    shown
}

/// An opponent's name in the dropdown, "Opponent 2" for the second player after the viewer,
/// as the orbs over the table are named.
pub(super) fn side_name(side: Side, words: &game_table::words::Words) -> String {
    words.format(&Msg::hud_shortcut_seat(
        i64::try_from(side.index()).unwrap_or(i64::MAX),
    ))
}

/// A label over one of the selected offer's settings.
pub(super) fn heading(label: &str) -> Element {
    text(label)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .shrink(0.0)
}

/// The count's stepper, with steps of one and of five, which suits a count that can run to
/// many thousands, around how many times the loop runs.
pub(super) fn stepper(
    count: u32,
    max: u32,
    input: &HudIn,
    message: fn(i32) -> ShortcutMessage,
) -> Element {
    let words = input.words;
    let step = |element: Element, by: i32, enabled: bool| {
        element.enabled(enabled).on_press(press(message(by)))
    };
    let jump = |label: &str, by: i32, enabled: bool| {
        let mut element = button(label)
            .width(kit_base::tokens::size::ICON_BUTTON)
            .height(kit_base::tokens::size::ICON_BUTTON);
        element.style.min_width = Some(kit_base::tokens::size::ICON_BUTTON);
        element.style.padding = [0.0; 4];
        step(element, by, enabled)
    };
    let (less, more) = (count > 1, count < max);
    row()
        .name("stepper")
        .gap(space::S)
        .align_items(Align::Center)
        .child(jump("-5", -5, less))
        .child(step(
            icon_button(icons::MINUS, &words.format(&Msg::hud_control_less())),
            -1,
            less,
        ))
        .child(
            text(&words.format(&Msg::hud_shortcut_count(i64::from(count))))
                .name("count")
                .style(type_style::AMETHYST_VALUE)
                .color(color::AMETHYST_TEXT),
        )
        .child(step(
            icon_button(icons::PLUS, &words.format(&Msg::hud_control_more())),
            1,
            more,
        ))
        .child(jump("+5", 5, more))
}
