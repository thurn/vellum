//! Matching casts by their number in the current turn, and casts and plays by the zone the card
//! came from.
//!
//! Implements: none. Filters the cast event after it has been counted.

use vellum_card::trigger::Subject;
use vellum_card::{CastNumber, Trigger};

use crate::card::ZoneSet;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Count, ObjectRef, State, Zone};
use crate::table::GameTable;

/// Treats the cast as part of the count. See [CR 601.2i]: "Any abilities that trigger
/// when a spell is cast or put onto the stack trigger at this time."
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
pub(super) fn matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    caster: Seat,
    trigger: &Trigger,
) -> bool {
    match trigger.cast_number {
        None => true,
        Some(CastNumber::InTurn(number)) => {
            use vellum_kernel::UnsignedNumber as _;
            // Those who have left the game cast theirs all the same.
            s.seated()
                .in_seat_order()
                .map(|player| {
                    s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
                        .to_u64()
                })
                .sum::<u64>()
                == u64::from(number)
        }
        Some(CastNumber::ByCaster(number)) => {
            s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
                == L::Count::from(number)
        }
        // "A spell other than the first spell they cast each turn".
        Some(CastNumber::ByCasterAtLeast(number)) => {
            s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
                >= L::Count::from(number)
        }
        Some(CastNumber::ByCasterMatching(number)) => {
            let Subject::A(filter) = trigger.subject else {
                return false;
            };
            s.casts_matching(t, &filter, caster) == L::Count::from(number)
        }
        // "An instant spell other than the first instant spell that player casts each turn".
        Some(CastNumber::ByCasterMatchingAtLeast(number)) => {
            let Subject::A(filter) = trigger.subject else {
                return false;
            };
            s.casts_matching(t, &filter, caster) >= L::Count::from(number)
        }
        Some(CastNumber::ByCasterPaidFrom(_, _)) => {
            unreachable!("ByCasterPaidFrom is used only in Filter::SpellCastOrdinalThisTurn")
        }
        Some(CastNumber::InTurnMatching(number)) => {
            use vellum_kernel::UnsignedNumber as _;
            let Subject::A(filter) = trigger.subject else {
                return false;
            };
            // Those who have left the game cast theirs all the same.
            s.seated()
                .in_seat_order()
                .map(|player| s.casts_matching(t, &filter, player).to_u64())
                .sum::<u64>()
                == u64::from(number)
        }
    }
}

/// Whether `player` played `object` from one of `zones`, having taken it from the zone `from`.
/// "Anywhere other than your hand" ([`ZoneSet::OUTSIDE_HAND`]) names the player's own hand, so
/// it accepts a card another player owns that was played from its owner's hand, and "from your
/// hand" or "from their hand" alone does not (see
/// [CR 400.1]): "Each player has their own library, hand, and graveyard."
///
/// [CR 400.1]: https://yawgatog.com/resources/magic-rules/#R4001
pub(super) fn played_from<L: Layout>(
    s: &State<L>,
    zones: ZoneSet,
    from: Zone,
    object: ObjectRef<L>,
    player: Seat,
) -> bool {
    if zones == ZoneSet::OUTSIDE_HAND {
        crate::casting::from_elsewhere(s, player, object.slot, from)
    } else {
        zones.contains(from)
            && !(zones == ZoneSet::HAND
                && crate::casting::from_elsewhere(s, player, object.slot, from))
    }
}
