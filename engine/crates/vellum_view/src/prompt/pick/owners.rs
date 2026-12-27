//! Says whose each card is in a tray that holds cards of the ante, or cards of several opponents
//! in exile. Each player's anted cards are their own pile
//! ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)), and a card a player processes
//! goes to its owner's graveyard, so a tray that showed the cards side by side would leave out
//! whose each is, above all for a card that lies face down.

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
    grouped(table, tray, ZoneName::Ante, |side| {
        if side == Side::YOU {
            Msg::prompt_ante_owner_yours()
        } else {
            Msg::prompt_ante_owner_theirs(opponent(side))
        }
    })
}

/// The groups of `tray` by owner as [`ante`] makes them, where its cards lie in exile and more than
/// one opponent owns some of them. With one owner the prompt's sentence says whose they are.
pub(super) fn exiled<L: Layout>(table: &Table<'_, L>, tray: &mut [ObjectId]) -> Vec<TrayGroup> {
    let groups = grouped(table, tray, ZoneName::Exile, |side| {
        Msg::prompt_exile_owner(opponent(side))
    });
    if groups.len() > 1 { groups } else { Vec::new() }
}

fn grouped<L: Layout>(
    table: &Table<'_, L>,
    tray: &mut [ObjectId],
    zone: ZoneName,
    label: impl Fn(Side) -> Msg,
) -> Vec<TrayGroup> {
    let owner = |slot: ObjectId| {
        (table.object(slot))
            .filter(|object| object.zone == zone)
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

fn opponent(side: Side) -> Msg {
    if side == Side::OPPONENT {
        Msg::hud_notices_opponent()
    } else {
        Msg::hud_shortcut_seat(i64::try_from(side.index()).unwrap_or(i64::MAX))
    }
}
