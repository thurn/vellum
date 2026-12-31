//! The stickers a player chooses among ([`Purpose::ChooseSticker`]), sheet by sheet.

use kit_base::tokens::{size, space, type_style};
use kit_ui::element::{Align, Element, Justify, LayerDepth, column, row};
use kit_ui::widgets::{card_chooser::Panel, list};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ButtonId, ModeOption, ModeSelection, Purpose};
use vellum_protocol::{SheetId, StickerKind};

use super::Message;
use crate::hud::HudIn;
use crate::prompts::catalog;

/// The rows a sheet's stickers stand in. A desktop has room for the short ones in one row, and a
/// phone gives each ability a row, whose text would be too small beside another.
fn row_of(kind: StickerKind, slot: u8, compact: bool) -> u8 {
    match kind {
        StickerKind::Ability if compact => 3 + slot,
        StickerKind::Ability => 1,
        StickerKind::Art if compact => 1,
        StickerKind::PowerToughness if compact => 2,
        StickerKind::Name | StickerKind::Art | StickerKind::PowerToughness => 0,
    }
}

/// How much of a row a sticker takes beside the others: "Art 1" is shorter than a word of a name or
/// a power and toughness with its cost, but needs room to say "Used".
fn share(kind: StickerKind) -> u8 {
    match kind {
        StickerKind::Art => 3,
        _ => 4,
    }
}

/// A button for each sticker in `selection`, whose labels are `labels`. A sticker that is on an
/// object or costs too many tickets is dimmed in its place, so that a sheet always looks the same.
/// Composed: Arena has no stickers.
pub(super) fn rows(
    selection: &ModeSelection,
    labels: &[String],
    panel: Panel,
    compact: bool,
    input: &HudIn<'_>,
) -> Element {
    let stickers: Vec<_> = (selection.options.iter().zip(labels))
        .filter_map(|(option, label)| {
            let sticker = option.sticker?;
            let sheet = SheetId::try_new(sticker.sheet)?;
            let kind =
                (sticker.slot < SheetId::SLOTS).then(|| sheet.sticker(sticker.slot).face.kind())?;
            let place = (sticker.place, row_of(kind, sticker.slot, compact));
            Some((place, kind, option, label))
        })
        .collect();
    let mut stickers = stickers;
    stickers.sort_by_key(|&(place, ..)| place);
    let sheets = stickers.chunk_by(|a, b| a.0.0 == b.0.0).map(|sheet| {
        let rows = sheet.chunk_by(|a, b| a.0 == b.0).map(|stickers| {
            let gaps = (stickers.len() - 1) as f32 * size::ENTRY_GAP;
            let shares: f32 = (stickers.iter())
                .map(|&(_, kind, ..)| f32::from(share(kind)))
                .sum();
            let one = (panel.area.width - gaps) / shares;
            row()
                .gap(size::ENTRY_GAP)
                .justify_content(Justify::Center)
                .children(stickers.iter().map(|&(_, kind, option, label)| {
                    let widest = match kind {
                        StickerKind::Ability if compact => panel.area.width,
                        StickerKind::Ability => (panel.area.width - size::ENTRY_GAP) / 2.0,
                        _ => size::BUTTON_WIDTH,
                    };
                    let width = widest.min(one * f32::from(share(kind)));
                    entry(option, label, kind, input)
                        .width(width)
                        .min_height(panel.button_height)
                }))
        });
        column()
            .gap(size::ENTRY_GAP)
            .align_items(Align::Center)
            .shrink(0.0)
            .children(rows)
    });
    let mut lines = list("modes", sheets)
        .gap(space::L)
        .align_items(Align::Center)
        .min_height(0.0)
        .shrink(1.0);
    lines.layer_depth = LayerDepth::AboveCards;
    lines
}

/// One sticker's button. Rules text breaks onto more lines, where a word shrinks to fit.
fn entry(option: &ModeOption, label: &str, kind: StickerKind, input: &HudIn<'_>) -> Element {
    let used = option.sticker.is_some_and(|sticker| sticker.used);
    let words = if used {
        input.words.format(&Msg::prompt_sticker_used(label))
    } else {
        label.to_owned()
    };
    let mut entry = catalog::entry(Purpose::ChooseSticker, &words, false)
        .min_width(0.0)
        .fit(kind != StickerKind::Ability)
        .shrink(0.0);
    entry.style.padding = [space::S; 4];
    if kind == StickerKind::Ability {
        entry.style.text = type_style::BODY;
        entry.style.padding = [space::S, space::M, space::S, space::M];
    }
    match option.candidate {
        Some(index) => entry.on_press(Message::Button(ButtonId::Option { index })),
        None => entry.enabled(false),
    }
}
