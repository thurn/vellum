//! The plate of a player's sticker sheets and the list of their stickers that it opens.
//!
//! Everyone sees the sheets a player has for the game ([CR 123.2c]): "those sticker sheets remain
//! revealed." Arena has no stickers, so the plate and its tip are built as an emblem's and a
//! dungeon's are.
//!
//! [CR 123.2c]: https://yawgatog.com/resources/magic-rules/#R1232c

use std::hash::{DefaultHasher, Hash, Hasher};

use kit_base::tokens::{badge as badge_tokens, color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Element, LayerDepth, column, row, text};
use kit_ui::widgets::tip_label;
use vellum_messages::Msg;
use vellum_protocol::protocol::{DesignationView, PlayerView, Side};
use vellum_protocol::{SheetId, StickerFace, StickerKind};

use super::HudIn;
use game_table::words::Words;

/// The numbers of `side`'s sheets, none in a game without stickers.
pub(super) fn of(view: &PlayerView, side: Side) -> &[u8] {
    &view.players.at(side).sticker_sheets
}

/// The stickers on objects that `side` owns, by the number of the sheet and the slot.
fn used(view: &PlayerView, side: Side) -> impl Iterator<Item = (u8, u8)> + '_ {
    (view.objects.iter())
        .filter(move |object| object.owner == side)
        .flat_map(|object| &object.designations)
        .filter_map(|designation| match *designation {
            DesignationView::Sticker { sheet, slot } => Some((sheet, slot)),
            _ => None,
        })
}

/// A number that changes with the sheets of `side` and the stickers used, so that the plate is
/// built again. Zero without sheets.
pub(super) fn key(view: &PlayerView, side: Side) -> u64 {
    let sheets = of(view, side);
    if sheets.is_empty() {
        return 0;
    }
    let mut key = DefaultHasher::new();
    sheets.hash(&mut key);
    used(view, side).for_each(|sticker| sticker.hash(&mut key));
    key.finish()
}

/// What one sticker says in the list, and with how many tickets it is paid for.
fn line(sheet: SheetId, slot: u8, words: &Words) -> String {
    let sticker = sheet.sticker(slot);
    let tickets = i64::from(sticker.tickets);
    words.format(&match sticker.face {
        StickerFace::Name(name) => Msg::prompt_sticker_option_name(name),
        StickerFace::Art(place) => Msg::prompt_sticker_option_art(i64::from(place) + 1),
        StickerFace::Ability(_) => Msg::prompt_sticker_option_ability(
            sheet.ability_text(slot).unwrap_or_default(),
            tickets,
        ),
        StickerFace::PowerToughness(power, toughness) => {
            Msg::prompt_sticker_option_size(format!("{power}/{toughness}"), tickets)
        }
    })
}

/// The rows of stickers and the stickers in each on the sheet that marks the plate.
const MARKED: (u8, u8) = (3, 2);
/// How many gaps wide a sticker of the mark is.
const WIDE: u8 = 3;

/// The mark on the plate: a pale sheet with stickers on it, `height` points tall.
pub(super) fn mark(height: f32) -> Element {
    let (rows, columns) = MARKED;
    let gap = height / f32::from((WIDE + 1) * rows + 1);
    let each = f32::from(WIDE) * gap;
    let stickers = (0..rows).map(|_| {
        row().gap(gap).passes(true).children((0..columns).map(|_| {
            Element::new(Role::Region)
                .width(each)
                .height(each)
                .radius(each / 2.0)
                .background(color::GOLD)
                .passes(true)
        }))
    });
    column()
        .gap(gap)
        .padding(gap)
        .radius(gap)
        .background(badge_tokens::PLAQUE_WHITE)
        .passes(true)
        .children(stickers)
}

/// How many plates `side`'s sheets have: one for them all, or one for each where the window is too
/// narrow for their columns, since a list of three sheets would reach the buttons on a phone. None
/// without sheets.
pub(super) fn plates(input: &HudIn<'_>, view: &PlayerView, side: Side) -> usize {
    let count = of(view, side).len();
    if count as f32 * (size::SHEET_COLUMN_WIDTH + space::L) <= room(input) {
        count.min(1)
    } else {
        count
    }
}

/// The width a list has in the window, inside its padding and clear of the edges.
fn room(input: &HudIn<'_>) -> f32 {
    input.profile.window().size.width - 2.0 * (size::TIP_PADDING_X + space::M)
}

/// The title and the sheets of `side` beside each other, or only the one of plate `plate` where
/// each has a plate. The names of a sheet share a line, and so do its pictures and its sizes. The
/// stickers on an object are dimmed and marked "Used".
pub(super) fn inspection(
    input: &HudIn<'_>,
    view: &PlayerView,
    (side, plate): (Side, usize),
    title: &str,
) -> Element {
    let words = input.words;
    let mut used: Vec<_> = used(view, side).collect();
    let line_of = |string: String, tint: [u8; 4]| {
        text(&string)
            .style(type_style::TIP)
            .color(tint)
            .passes(true)
    };
    let numbers = of(view, side);
    let apart = plates(input, view, side) > 1;
    let width = if apart {
        room(input)
    } else {
        size::SHEET_COLUMN_WIDTH
    };
    let sheets = numbers.iter().filter_map(|&number| {
        let sheet = SheetId::try_new(number)?;
        let mut sticker = |slot: u8| {
            // Two copies of a sheet have the same stickers: each one used is on one of them.
            let taken = used.iter().position(|&on| on == (number, slot));
            let label = line(sheet, slot, words);
            if let Some(at) = taken {
                used.remove(at);
                let label = words.format(&Msg::prompt_sticker_used(label));
                return line_of(label, color::TEXT_DIM);
            }
            line_of(label, color::TEXT)
        };
        let slots: Vec<u8> = (0..SheetId::SLOTS).collect();
        let kind = |slot: u8| sheet.sticker(slot).face.kind();
        let lines: Vec<Element> = slots
            .chunk_by(|&a, &b| kind(a) == kind(b) && kind(a) != StickerKind::Ability)
            .map(|slots| {
                if let &[slot] = slots {
                    return sticker(slot);
                }
                let mut together = row()
                    .gap(space::M)
                    .children(slots.iter().map(|&s| sticker(s)));
                together.style.wrap = true;
                together
            })
            .collect();
        Some(column().width(width).children(lines))
    });
    let mut sheets: Vec<Element> = sheets.collect();
    if apart {
        sheets = sheets.into_iter().skip(plate).take(1).collect();
    }
    let mut panel = tip_label(String::new());
    panel.role = Role::Region;
    panel.text = None;
    panel.layer_depth = LayerDepth::Foreground;
    panel.child(
        column()
            .gap(space::S)
            .child(line_of(title.to_owned(), color::GOLD))
            .child(row().gap(space::L).children(sheets)),
    )
}
