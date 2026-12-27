//! Says whose each card is in a tray that holds cards of the ante. Each player's anted cards
//! are their own pile ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)), which a
//! tray would otherwise show side by side with nothing to tell them apart.

use vellum_engine::Layout;
use vellum_engine::sorting;
use vellum_messages::Msg;

use super::super::TrayGroup;
use super::super::held::Table;
use super::{ObjectId, Side, ZoneName};

/// The groups of `tray` by owner, the viewer's first and then each opponent's in turn order,
/// where every card of it lies in the ante; `tray` is put in the same order. Empty for any
/// other tray.
pub(super) fn ante<L: Layout>(table: &Table<'_, L>, tray: &mut [ObjectId]) -> Vec<TrayGroup> {
    let owner = |slot: ObjectId| {
        (table.object(slot))
            .filter(|object| object.zone == ZoneName::Ante)
            .map(|object| object.owner)
    };
    if !tray.iter().all(|&slot| owner(slot).is_some()) {
        return Vec::new();
    }
    sorting::by_key(tray, |&slot| owner(slot).map(Side::index));
    let mut groups: Vec<(Side, TrayGroup)> = Vec::new();
    for &slot in tray.iter() {
        let Some(side) = owner(slot) else { continue };
        match groups.last_mut() {
            Some((last, group)) if *last == side => group.cards.push(slot),
            _ => groups.push((
                side,
                TrayGroup {
                    label: label(side),
                    cards: vec![slot],
                },
            )),
        }
    }
    groups.into_iter().map(|(_, group)| group).collect()
}

fn label(side: Side) -> Msg {
    if side == Side::YOU {
        Msg::prompt_ante_owner_yours()
    } else if side == Side::OPPONENT {
        Msg::prompt_ante_owner_theirs(Msg::hud_notices_opponent())
    } else {
        let seat = i64::try_from(side.index()).unwrap_or(i64::MAX);
        Msg::prompt_ante_owner_theirs(Msg::hud_shortcut_seat(seat))
    }
}
