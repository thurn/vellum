//! Triggers that see a batch of zone changes after it moves.
//!
//! Implements: none. Runs the trigger step of its parent module's move pipeline.

use super::{CounterAction, Event, MoveReasons, PreparedMove};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number, UnsignedNumber as _};
use crate::replacement::entry_choice::Tribute;
use crate::stack::trigger;

use crate::state::{CounterKind, ObjectRef, State, Zone};
use crate::table::GameTable;
use crate::zone::Place;
use crate::zones::counters::{Putter, Together};

/// Matches graveyard arrival abilities that see the whole batch.
#[cold]
#[inline(never)]
pub(super) fn match_moved<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    putters: Option<&[(L::Slot, Seat)]>,
) -> Result<(), Full> {
    let entering_graveyard = moves
        .iter()
        .filter_map(|&(slot, from, dest, _, _)| (dest == Zone::Graveyard).then_some((slot, from)));
    trigger::match_batched_graveyard(s, t, &entering_graveyard, putters.unwrap_or_default())
}

/// Matches the abilities about cards put into a library, and about cards put into the command zone,
/// against the cards that moved there from another zone. `parts` are the cards of the merged or
/// melded commanders of the batch, each with the zone it was sent on to
/// ([`crate::zones::command::parts`]): a commander under a permanent that isn't one is put into the
/// command zone though the permanent moved elsewhere (see CR 903.9c).
#[cold]
#[inline(never)]
pub(super) fn match_put_into_library<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    parts: &[(L::Slot, Zone)],
) -> Result<(), Full> {
    let entering = |to: Zone| {
        moves
            .iter()
            .filter_map(move |&(slot, from, dest, _, _)| (from != to && dest == to).then_some(slot))
    };
    trigger::zone_batch::match_put_into(s, t, Zone::Library, &entering(Zone::Library))?;
    if !State::<L>::KEEPS_COMMAND_ZONE {
        return Ok(());
    }
    let beneath = parts.iter().filter_map(|&(card, zone)| {
        let counted = zone != Zone::Command || entering(Zone::Command).any(|slot| slot == card);
        (!counted).then_some(card)
    });
    let entered = entering(Zone::Command).chain(beneath);
    trigger::zone_batch::match_put_into(s, t, Zone::Command, &entered)
}

/// The zone-change event of `object`, in `slot`, moving from `from` to `to` in a batch moved
/// for `reasons` to `place`.
#[inline]
pub(super) fn zone_change<L: Layout>(
    reasons: MoveReasons<'_, L::Slot>,
    place: Place,
    slot: L::Slot,
    object: ObjectRef<L>,
    from: Zone,
    to: Zone,
    multiplicity: L::Multiplicity,
) -> Event<L> {
    Event::ZoneChange {
        object,
        from,
        to,
        reason: reasons.for_slot(slot),
        // see [CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002): "Public zones
        // are zones in which all players can see the cards' faces" including the stack.
        // Keep the end chosen for a spell, even when the library was empty.
        library_top: match (from, to, place) {
            (Zone::Stack, Zone::Library, Place::Top) => Some(true),
            (Zone::Stack, Zone::Library, Place::Bottom) => Some(false),
            _ => None,
        },
        multiplicity,
    }
}

/// Matches the counters each permanent of the batch entered with as counters put on it (see
/// [CR 122.6]): "an object that's given counters as it enters the battlefield." The
/// permanents entered at once,
/// and a "one or more" ability triggers once for each of them. Out of line: only a game
/// with an ability that listens for counters put comes here.
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
#[cold]
#[inline(never)]
pub(super) fn entered_with_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
    // Each event below says who put its counters.
    let mut together = Together::new(Putter::other(Seat::P0));
    for &(slot, _, dest, entry, _) in moves {
        if dest != Zone::Battlefield || s.permanent_at(slot).is_none() {
            continue;
        }
        let object = s.object_ref(slot);
        // Every counter on it was given as it entered. A kind of which it was given none is not
        // here, so nothing triggers on it.
        let counters: Vec<_> = s.counters(slot).iter().collect();
        for (kind, amount) in counters {
            // See CR 122.6a: "the effect causing the object to be given counters may specify
            // which player puts those counters on it." Tribute does: the opponent puts its
            // counters, as an event apart from the rest of that kind.
            let (tributed, by) = match entry.tribute {
                Tribute::Paid { by, counters } if kind == CounterKind::PlusOne => {
                    (counters.to_u64().min(amount.to_u64()), Some(by))
                }
                Tribute::NotPaid | Tribute::Paid { .. } => (0, None),
            };
            // See CR 122.6a: "If the effect doesn’t specify a player, the object’s controller
            // puts those counters on it."
            for (n, by) in [(tributed, by), (amount.to_u64() - tributed, None)] {
                if n == 0 {
                    continue;
                }
                let e = Event::CountersAdded {
                    object,
                    kind,
                    amount: L::Count::try_from_u64(n).ok_or(Full::here())?,
                    action: CounterAction::Plain,
                    by,
                };
                together.matched(s, t, &e)?;
            }
        }
    }
    together.finish(s, t)
}
