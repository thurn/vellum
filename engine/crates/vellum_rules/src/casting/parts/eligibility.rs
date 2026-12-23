//! The objects that qualify for parts of casting and activation costs.
//!
//! Implements: none. Reads cost filters for the rules declared by the parent module.

use crate::bitboard::Bitboard;
use crate::card::{Chosen, CostAction, CostPart, Measure, Purpose, Words};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::CounterKind;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

/// The objects `player` may pay a part with: of those in the part's zone that are the
/// player's, the ones its filter accepts, without `itself`, the object the cost is on, where
/// the part says "other". A spell is never among them: its caster moves it to the stack
/// before paying (CR 601.2a), so it can't pay for itself.
///
/// On the battlefield they are permanents the player controls, and untapped ones for a part
/// that taps them, or ones with a counter of the kind for a part that removes it ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "a
/// permanent that's already tapped can't be tapped to pay a cost"). Summoning sickness doesn't
/// stop them: tapping them is a cost of this ability, not an ability of theirs with {T}
/// (see CR 302.6). Elsewhere they are cards
/// (see [CR 111.6](https://yawgatog.com/resources/magic-rules/#R1116): "A token isn't a card"): a
/// sacrificed token remains in a graveyard until state-based actions are checked.
pub(crate) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    candidates_through(s, t, player, itself, action, chosen, s.words_of(itself))
}

/// The candidates for a cost read through its ability's word map.
pub(crate) fn candidates_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
    words: Words,
) -> Bitboard<L::Slot> {
    let x = this_colors(s, t, itself, chosen);
    match chosen.zone {
        Zone::Battlefield => s
            .battlefield()
            .iter()
            .copied()
            .filter(|&slot| {
                !(chosen.other && slot == itself)
                    && s.controller(slot) == player
                    && chosen.filter.matches_x(s, t, slot, player, &words, x)
                    && !(action == CostAction::Tap && s.object(slot).is_tapped())
                    && super::among::removes(action)
                        .is_none_or(|kind| s.counters_of(slot, kind) > L::Count::default())
            })
            .collect(),
        // The command zone keeps its own set, not one for each owner.
        Zone::Command => (s.in_zone(Zone::Command) & s.commanders_of(player)).filter(|slot| {
            slot != itself && chosen.filter.matches_x(s, t, slot, player, &words, x)
        }),
        zone @ (Zone::Library
        | Zone::Hand
        | Zone::Graveyard
        | Zone::Exile
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged) => {
            let mut cards = s.zone(ZoneKey::Of(player, zone));
            cards.remove(itself);
            cards.filter(|slot| {
                s.card_behind(slot).is_some()
                    && chosen.filter.matches_x(s, t, slot, player, &words, x)
            })
        }
    }
}

/// The X a part's filter is read with: the colors of the spell the cost is on, for conspire's
/// "creatures you control that each share a color with it" (see CR 702.78a), and 0 for every
/// other filter. The spell's colors are its own wherever it is, in its caster's hand as its
/// cast is offered or on the stack as its cost is paid.
#[inline]
fn this_colors<L: Layout>(s: &State<L>, t: &GameTable, itself: L::Slot, chosen: &Chosen) -> u32 {
    if chosen.filter.reads_this_colors() {
        u32::from(s.colors(t, itself).0)
    } else {
        0
    }
}

/// The part `chosen` read as the legality check must read it within the cost whose parts are
/// `parts`: where those parts tap the source (`{T}`) and this part taps chosen permanents, the
/// source is not one of them, as though the part said "another". See
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "a permanent that's already
/// tapped can't be tapped to pay a cost". The source can't be tapped for both parts, so a land
/// that is a Gate and costs "{T}, Tap an untapped Gate you control" needs a second Gate.
pub(crate) fn beside_source(action: CostAction, chosen: &Chosen, parts: &[CostPart]) -> Chosen {
    let taps_source = parts
        .iter()
        .any(|part| matches!(part, CostPart::This(CostAction::Tap)));
    Chosen {
        other: chosen.other || (action == CostAction::Tap && taps_source),
        ..*chosen
    }
}

/// A creature's power counted toward a total; less than 0 counts as 0.
pub(super) fn power_of<L: Layout>(s: &State<L>, slot: L::Slot) -> u64 {
    use vellum_kernel::Number as _;
    s.derived(slot).power.to_i64().max(0).unsigned_abs()
}

/// Whether `player` has the objects to pay a part with
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a
/// cost without having the necessary resources to pay it fully." A part paid rather than
/// generic mana is always payable: its player may pay the mana.
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
) -> bool {
    payable_through(s, t, player, itself, action, chosen, s.words_of(itself))
}

/// Whether a cost read through its ability's word map can be paid.
pub(in crate::casting) fn payable_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
    words: Words,
) -> bool {
    match chosen.measure {
        Measure::Count(n) if chosen.zone != Zone::Battlefield => {
            let x = this_colors(s, t, itself, chosen);
            let mut cards = s.zone(ZoneKey::Of(player, chosen.zone));
            cards.remove(itself);
            cards.at_least(usize::from(n), |slot| {
                s.card_behind(slot).is_some()
                    && chosen.filter.matches_x(s, t, slot, player, &words, x)
            })
        }
        Measure::Count(n) if let Some(kind) = super::among::removes(action) => {
            let among = candidates_through(s, t, player, itself, action, chosen, words);
            super::among::total(s, among, kind) >= u64::from(n)
        }
        Measure::Count(n) | Measure::AtLeast(n) => {
            s.count_objects(candidates_through(
                s, t, player, itself, action, chosen, words,
            )) >= u64::from(n)
        }
        Measure::TotalPower(n) => {
            s.sum_objects(
                candidates_through(s, t, player, itself, action, chosen, words),
                |slot| power_of(s, slot),
            ) >= u64::from(n)
        }
        Measure::CardTypes(n) => super::totals::payable(
            s,
            t,
            candidates_through(s, t, player, itself, action, chosen, words),
            super::Total::CardTypes(n),
        ),
        Measure::TotalManaValue(n) => super::totals::payable(
            s,
            t,
            candidates_through(s, t, player, itself, action, chosen, words),
            super::Total::ManaValue(n),
        ),
        // Up to some number is paid with none, as harmonize's tap.
        Measure::UpTo(_) | Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana => true,
    }
}

/// What a player is asked as they choose the objects of a part: the prompts that exist are
/// crew's, a waterbend cost's, delve's and the objects taken by other costs.
pub(crate) fn purpose(action: CostAction, chosen: &Chosen) -> Purpose {
    match (action, chosen.measure) {
        (CostAction::Tap, Measure::TotalPower(_)) => Purpose::Crew,
        (CostAction::Tap, Measure::ForMana) => Purpose::Convoke,
        (CostAction::Tap, Measure::ForGeneric(_))
            if crate::casting::convoke::improvises(action, chosen) =>
        {
            Purpose::Improvise
        }
        (CostAction::Tap, Measure::ForGeneric(_) | Measure::ForGenericX) => Purpose::Waterbend,
        (CostAction::Exile, Measure::ForGeneric(_)) => Purpose::Delve,
        (CostAction::Exile, Measure::Count(_) | Measure::CardTypes(_)) if chosen.other => {
            Purpose::ExileOtherCost
        }
        (
            CostAction::Exile,
            Measure::Count(_) | Measure::CardTypes(_) | Measure::TotalManaValue(_),
        ) => Purpose::ExileCost,
        (CostAction::ReturnToHand, Measure::Count(_)) => Purpose::ReturnToHandCost,
        (CostAction::Sacrifice, Measure::Count(_)) => Purpose::Sacrifice,
        (CostAction::RemoveCounter(Some(_)), Measure::Count(_)) => Purpose::RemoveCountersAmong,
        (CostAction::PutCounters(CounterKind::MinusOne, _), Measure::Count(_)) => Purpose::Blight,
        (CostAction::Tap | CostAction::PutCounters(..), Measure::Count(_)) => Purpose::Choose,
        (CostAction::Discard, Measure::Count(_)) => Purpose::Discard,
        _ => unreachable!("the card table refuses a cost the engine cannot pay"),
    }
}
