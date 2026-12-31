//! What a checkpoint records of each player's commanders. A commander is named in the zone it
//! is in, as any card is, and in the command zone when no zone names it. What the game counts
//! about it is recorded here ([`super::Checkpoint::arrange`]).

use serde::{Deserialize, Serialize};
use vellum_engine::{GameTable, Layout, Seat, State, Zone};

/// A commander with something to count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Commander {
    pub card: String,
    /// Times cast from the command zone, which its tax counts.
    #[serde(default)]
    pub casts: u8,
    /// The combat damage it has dealt each seat, in seat order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage: Vec<u8>,
}

/// `p`'s commanders that have been cast or have dealt combat damage.
pub(super) fn record<L: Layout>(t: &GameTable, s: &State<L>, p: Seat) -> Vec<Commander> {
    let mut commanders: Vec<Commander> = s
        .commanders_of(p)
        .sorted(|slot| slot)
        .into_iter()
        .filter_map(|slot| {
            let mut damage: Vec<u8> = s
                .seated()
                .in_seat_order()
                .map(|victim| s.commander_damage(victim, slot))
                .collect();
            if damage.iter().all(|&n| n == 0) {
                damage.clear();
            }
            let casts = s.casts(slot);
            (casts > 0 || !damage.is_empty()).then(|| Commander {
                card: s.entry_name(t, slot).to_owned(),
                casts,
                damage,
            })
        })
        .collect();
    commanders.sort_by(|a, b| a.card.cmp(&b.card));
    commanders
}

/// Puts what was counted about `p`'s commanders back.
pub(super) fn restore<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    p: Seat,
    commanders: &[Commander],
) -> Result<(), String> {
    for c in commanders {
        let slot = s
            .commanders_of(p)
            .filter(|slot| s.entry_name(t, slot) == c.card)
            .sole()
            .ok_or_else(|| format!("player {} has no commander {}", p.get(), c.card))?;
        s.set_commander_casts(slot, c.casts);
        for (victim, &damage) in s.seated().in_seat_order().zip(&c.damage) {
            s.set_commander_damage(victim, slot, damage);
        }
    }
    Ok(())
}

/// The commander slot of `player` named `name` that is still in the command zone, for a
/// rebuild to move to the zone that names it.
pub(super) fn in_command_zone<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    player: Seat,
    name: &str,
) -> Option<L::Slot> {
    s.commanders_of(player)
        .filter(|slot| s.in_command_zone(slot) && s.entry_name(t, slot) == name)
        .sole()
}

/// What a board would lose of a commander in a library, which no board can rebuild: the card
/// is dealt into the command zone and not into the library.
pub(super) fn unlisted<L: Layout>(t: &GameTable, s: &State<L>) -> Option<String> {
    s.seated()
        .in_seat_order()
        .flat_map(|p| s.commanders_of(p).sorted(|slot| slot))
        .find(|&slot| s.object(slot).zone() == Zone::Library)
        .map(|slot| format!("{} in a library", s.entry_name(t, slot)))
}
