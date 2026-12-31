//! What restricted mana reads of the source of the activated ability it pays for.

use super::{Keyworded, Paying, abilities_of};
use crate::card::Words;
use crate::departed::departed_matches_x;
use crate::layout::Layout;
use crate::state::{ObjectRef, StackEntry, State, Zone};
use crate::table::GameTable;

/// The payment for the activated ability `entry`, whose source is `source`.
///
/// The source may have left the battlefield before the mana is spent: a mana ability activated
/// to pay the cost may sacrifice it. Skateboard gives Slobad, Iron Goblin haste, and Slobad's
/// "{T}, Sacrifice an artifact: Add an amount of {R}" may then sacrifice Skateboard to pay for
/// Skateboard's equip. The ability is still one of an artifact (see [CR 113.7a]): "Once
/// activated or triggered, an ability exists on the stack independently of its source."
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
pub(super) fn activated<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    source: ObjectRef<L>,
) -> Paying<L> {
    let ability = entry.ability_in(t);
    let keyworded = ability.map_or(Keyworded::No, Keyworded::of);
    if s.is_current(source) {
        return abilities_of(s, t, source.slot, keyworded);
    }
    // A card that left another zone was no permanent, which most such mana asks for.
    let permanent = ability.is_some_and(|a| a.zones().contains(Zone::Battlefield));
    if permanent {
        departed(s, t, source, entry.controller(), keyworded)
    } else {
        Paying::NOTHING
    }
}

/// [`abilities_of`] for a permanent that has left, by its last known information (see
/// [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn departed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    you: crate::ids::Seat,
    ability: Keyworded,
) -> Paying<L> {
    let Some(row) = s.last_known(source) else {
        return Paying::NOTHING;
    };
    let mut abilities = 0u32;
    for (i, restriction) in t.restrictions().iter().enumerate() {
        // The game numbers the restrictions that pay for abilities first.
        if !restriction.also.pays_abilities() {
            break;
        }
        let accepts = match restriction.also.ability_sources() {
            Some(&filter) => {
                let source = (source.slot, row);
                departed_matches_x(s, t, filter, source, you, &Words::NONE, 0)
            }
            None => ability.paid_by(restriction.also),
        };
        if accepts {
            abilities |= 1 << i;
        }
    }
    Paying {
        abilities,
        ..Paying::NOTHING
    }
}
