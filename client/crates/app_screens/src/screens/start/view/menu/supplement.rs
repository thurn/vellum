//! The page that edits the Attraction deck and the sticker sheets a player brings, and the row of
//! the setup that opens it. Each printing of an Attraction shows its own lit numbers, and each
//! sheet its ten stickers.

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, column, row, text};
use kit_ui::widgets::amethyst::{Card, form, preferences};
use kit_ui::widgets::{icon_button, icons};
use vellum_card::{AttractionCard, Lights, SheetId, StickerFace};
use vellum_messages::Msg;
use vellum_protocol::SupplementLists;

use super::super::{Inputs, Message, State};
use super::room::label;
use crate::screens::start::supplement::{
    Draft, SupplementKind, SupplementMessage, copies, printing, sheet_printing, total,
};

fn press(message: SupplementMessage) -> Message {
    Message::Supplement(message)
}

/// How many cards each list has, leaving out an empty one, or "None".
pub(super) fn counts(input: &Inputs, attractions: u32, sheets: u32) -> String {
    let words = input.words;
    let parts: Vec<_> = [
        (
            attractions,
            Msg::screen_supplement_attractions as fn(i64) -> Msg,
        ),
        (sheets, Msg::screen_supplement_sheets),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
    .map(|(count, message)| words.format(&message(i64::from(count))))
    .collect();
    if parts.is_empty() {
        words.format(&Msg::screen_supplement_none())
    } else {
        parts.join(" · ")
    }
}

/// The button that opens the page, which says what the player brings now. Nothing for a deck that
/// has no use for either list.
pub(super) fn opener(card: Card, state: &State, input: &Inputs, room: bool) -> Option<Element> {
    let SupplementLists {
        attractions,
        sticker_sheets,
    } = state.brought(room)?.lists;
    let title = input.words.format(&Msg::screen_supplements());
    let button = card
        .action(&counts(input, total(&attractions), total(&sticker_sheets)))
        .name(&title)
        .on_press(press(SupplementMessage::Edit { room }));
    let mut opener = if room {
        form::labeled(&title, card.compact_control(button))
    } else {
        column()
            .shrink(0.0)
            .child(card.row(&title, column().child(card.compact_control(button))))
    };
    if let Some(refusal) = &state.supplements.refusal {
        opener = opener.child(fault(input, refusal));
    }
    Some(opener)
}

fn fault(input: &Inputs, message: &Msg) -> Element {
    text(&input.words.format(message))
        .style(type_style::CAPTION)
        .color(color::STAT_DOWN)
        .min_width(0.0)
}

pub(super) fn view(card: Card, state: &State, input: &Inputs) -> (Element, Option<Element>) {
    let words = input.words;
    let Some(draft) = &state.supplements.draft else {
        return (card.body(), None);
    };
    let lists = draft.lists();
    let tab = |kind, label: &Msg| {
        let mut tab = super::option(card, &words.format(label), draft.tab == kind)
            .min_height(size::TARGET)
            .on_press(press(SupplementMessage::Tab(kind)));
        // On a narrow card the count and its noun take two lines.
        tab.style.height = None;
        // Enlarged text can make one word wider than half the card, so a tab is never narrower
        // than its longest word and the other tab gives up the room.
        tab.style.min_width = None;
        tab
    };
    let mut body = card.body().child(
        row()
            .shrink(0.0)
            .gap(space::S)
            .child(tab(
                SupplementKind::Attractions,
                &Msg::screen_supplement_attractions(i64::from(total(&lists.attractions))),
            ))
            .child(tab(
                SupplementKind::StickerSheets,
                &Msg::screen_supplement_sheets(i64::from(total(&lists.sticker_sheets))),
            )),
    );
    match draft.tab {
        SupplementKind::Attractions => {
            let printings = &state.supplements.catalog.attractions;
            for same in printings.chunk_by(|a, b| a.name == b.name) {
                body = body
                    .child(attraction(input, draft, same))
                    .child(preferences::rule());
            }
        }
        SupplementKind::StickerSheets => {
            if draft.limited() {
                body = body.child(label(&words.format(&Msg::prompt_choose_sheets())));
            }
            for sheet in (1..=SheetId::COUNT).filter_map(SheetId::try_new) {
                body = body
                    .child(sticker_sheet(input, draft, sheet))
                    .child(preferences::rule());
            }
        }
    }
    let error = draft.error(&state.supplements.catalog);
    let done = card
        .primary_button(&words.format(&Msg::prompt_done()))
        .min_width(size::BUTTON_MIN_WIDTH)
        .min_height(size::BUTTON_HEIGHT)
        .enabled(error.is_none() && !state.dealing())
        .on_press(press(SupplementMessage::Done));
    let error = error.map(|error| fault(input, &error));
    (body, Some(card.footer(error.into_iter().chain([done]))))
}

/// An Attraction, which opens on its printings.
fn attraction(input: &Inputs, draft: &Draft, printings: &[AttractionCard]) -> Element {
    let Some(first) = printings.first() else {
        return column();
    };
    let list = &draft.lists().attractions;
    let open = draft.inspected.as_deref() == Some(first.name);
    let chosen: Vec<_> = (printings.iter())
        .filter(|card| copies(list, &printing(card)) > 0)
        .collect();
    let mut heading = preferences::group(first.name, open)
        .on_press(press(SupplementMessage::Inspect(first.name.to_owned())));
    // The lit numbers of the printings chosen stay in view when the printings do not.
    if !open && !chosen.is_empty() {
        let shown: Vec<_> = chosen.iter().map(|card| numbers(card.lights)).collect();
        let caret = heading.children.len() - 1;
        let shown = label(&shown.join(" · ")).passes(true).shrink(0.0);
        heading.children.insert(caret, shown);
    }
    let mut group = column().shrink(0.0).child(heading);
    if open {
        group = group.children(printings.iter().map(|card| {
            let named = input.words.format(&Msg::screen_attraction_printing(
                card.name,
                numbers(card.lights),
            ));
            row()
                .name(&named)
                .shrink(0.0)
                .min_height(size::ROW)
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween)
                .child(lights(card.lights))
                .child(stepper(input, draft, list, &printing(card), &named))
        }));
    }
    group
}

fn numbers(lights: Lights) -> String {
    let lit: Vec<_> = (1..=6)
        .filter(|&number| lights.has(number))
        .map(|number| number.to_string())
        .collect();
    lit.join(", ")
}

/// The six numbers down an Attraction's side: a lit one is on a bright disc, and any other is dim
/// with no disc, so that the two differ in more than color.
fn lights(lights: Lights) -> Element {
    row()
        .gap(space::S)
        .shrink(0.0)
        .children((1..=6).map(|number| {
            let lit = lights.has(number);
            let mut disc = row()
                .width(size::CHECK)
                .height(size::CHECK)
                .shrink(0.0)
                .radius(size::CHECK / 2.0)
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .child(
                    text(&number.to_string())
                        .style(type_style::BINDING)
                        .color(if lit { color::PANEL } else { color::TEXT_DIM }),
                );
            if lit {
                disc = disc.background(color::GOLD);
            }
            disc
        }))
}

fn sticker_sheet(input: &Inputs, draft: &Draft, sheet: SheetId) -> Element {
    let words = input.words;
    let list = &draft.lists().sticker_sheets;
    let stickers = || (0..SheetId::SLOTS).map(|slot| sheet.sticker(slot));
    let name: Vec<_> = stickers()
        .filter_map(|sticker| match sticker.face {
            StickerFace::Name(word) => Some(word),
            _ => None,
        })
        .collect();
    let title = words.format(&Msg::screen_sheet_title(
        i64::from(sheet.number()),
        name.join(" "),
    ));
    let open = draft.inspected.as_ref() == Some(&title);
    let mut heading = preferences::group(&title, open)
        .grow(1.0)
        .basis(0.0)
        .on_press(press(SupplementMessage::Inspect(title.clone())));
    heading.style.min_width = None;
    heading.children[0].style.min_width = None;
    // A heading is never narrower than its longest word. Where enlarged text leaves no room for
    // that beside the copy buttons, they take the next line.
    let mut group = column().shrink(0.0).child(
        row()
            .shrink(0.0)
            .wrap(true)
            .align_items(Align::Center)
            .justify_content(Justify::End)
            .child(heading)
            .child(stepper(input, draft, list, &sheet_printing(sheet), &title)),
    );
    if open {
        let slots = stickers().zip(0..).map(|(sticker, slot)| {
            let tickets = i64::from(sticker.tickets);
            let shown = match sticker.face {
                StickerFace::Name(word) => Msg::prompt_sticker_option_name(word),
                StickerFace::Art(place) => Msg::prompt_sticker_option_art(i64::from(place) + 1),
                StickerFace::Ability(_) => Msg::prompt_sticker_option_ability(
                    sheet.ability_text(slot).unwrap_or_default(),
                    tickets,
                ),
                StickerFace::PowerToughness(power, toughness) => {
                    Msg::prompt_sticker_option_size(format!("{power}/{toughness}"), tickets)
                }
            };
            row()
                .shrink(0.0)
                .gap(space::M)
                .child(
                    label(&(slot + 1).to_string())
                        .color(color::TEXT_DIM)
                        .width(size::CHECK)
                        .shrink(0.0),
                )
                .child(label(&words.format(&shown)).grow(1.0).basis(0.0))
        });
        group = group.child(
            column()
                .shrink(0.0)
                .gap(space::S)
                .margin([space::S, space::M, space::M, space::M])
                .children(slots),
        );
    }
    group
}

/// The buttons that remove and add a copy of `printing`, which `named` tells apart from the
/// others, around how many there are.
fn stepper(
    input: &Inputs,
    draft: &Draft,
    list: &vellum_protocol::match_play::CardCounts,
    printing: &str,
    named: &str,
) -> Element {
    let words = input.words;
    let held = copies(list, printing);
    let step = |icon, name: Msg, add| {
        icon_button(icon, &words.format(&name)).on_press(press(SupplementMessage::Copy {
            printing: printing.to_owned(),
            add,
        }))
    };
    row()
        .shrink(0.0)
        .align_items(Align::Center)
        .gap(space::S)
        .child(step(icons::MINUS, Msg::screen_supplement_remove(named), false).enabled(held > 0))
        .child(
            label(&held.to_string())
                .width(size::CHECK)
                .shrink(0.0)
                .text_align(kit_ui::element::TextAlign::Center),
        )
        .child(
            step(icons::PLUS, Msg::screen_supplement_add(named), true)
                .enabled(draft.takes(printing)),
        )
}
