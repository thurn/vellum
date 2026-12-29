//! The current colors of a spell or permanent and the public battlefield tally.

use game_table::faces::FaceList;
use kit_ui::input::FaceId;
use vellum_messages::Msg;
use vellum_protocol::protocol::{Facing, ObjectView, PlayerView, ZoneName};

const SYMBOLS: [&str; 5] = ["{W}", "{U}", "{B}", "{R}", "{G}"];

pub(super) fn current(mask: u8) -> Msg {
    let colors: String = SYMBOLS
        .iter()
        .enumerate()
        .filter_map(|(i, &symbol)| (mask & (1 << i) != 0).then_some(symbol))
        .collect();
    if colors.is_empty() {
        Msg::hud_inspector_colorless()
    } else {
        Msg::hud_inspector_color(colors)
    }
}

/// A face-down card contributes only public color changes, even for the seat
/// allowed to see its front. A multicolored permanent contributes to each color.
fn colors(object: &ObjectView, faces: &FaceList) -> u8 {
    if let Some(mask) = object.changed_colors() {
        return mask;
    }
    if object.facing == Facing::Down {
        return 0;
    }
    let Some(face) = faces.find_object(object).and_then(|id| faces.get(id)) else {
        return 0;
    };
    let mut mask = 0;
    for (i, letter) in ["W", "U", "B", "R", "G"].iter().enumerate() {
        if face.colors.iter().any(|value| value == letter) {
            mask |= 1 << i;
        }
    }
    mask
}

fn tally(permanents: impl Iterator<Item = (u8, u64)>) -> Msg {
    let mut counts = [0_u64; 5];
    for (mask, copies) in permanents {
        for (i, count) in counts.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                *count = count.saturating_add(copies);
            }
        }
    }
    let most = counts.into_iter().max().unwrap_or_default();
    if most == 0 {
        return Msg::hud_inspector_no_colors();
    }
    let symbols: String = SYMBOLS
        .into_iter()
        .zip(counts)
        .filter_map(|(symbol, count)| (count == most).then_some(symbol))
        .collect();
    Msg::hud_inspector_most_common(symbols, i64::try_from(most).unwrap_or(i64::MAX))
}

/// Only the printed instruction about *all* permanents asks for this tally.
/// A restriction to one player's nontoken permanents needs a different count.
pub(super) fn common(view: &PlayerView, faces: &FaceList, id: FaceId) -> Option<Msg> {
    let rules = faces.get(id)?.text.rules.as_deref()?;
    rules
        .contains("most common color among all permanents")
        .then(|| {
            tally(
                view.objects
                    .iter()
                    .filter(|o| {
                        o.zone == ZoneName::Battlefield && !o.phased_out && o.part_of.is_none()
                    })
                    .map(|o| (colors(o, faces), o.count)),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_include_every_color_and_every_token() {
        let table = [(3, 2), (4, 1), (0, 4)];
        assert_eq!(
            tally(table.into_iter()),
            Msg::hud_inspector_most_common("{W}{U}", 2)
        );
        assert_eq!(tally([(0, 1)].into_iter()), Msg::hud_inspector_no_colors());
    }
}
