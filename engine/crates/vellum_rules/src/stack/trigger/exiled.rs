//! Matches "whenever one or more cards are put into exile from [zones]" and "whenever a creature
//! is exiled from the battlefield" against the objects of one event, before they move.
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.

use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use super::times::Caused;
use crate::bitboard::Bitboard;
use crate::card::{TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{State, TriggerInfo, Zone};
use crate::table::{Capability, GameTable};

/// Matches each "one or more cards are put into exile from [zones]"
/// listener against all the cards of the batch that go to exile from the zones it names, before
/// any of them moves (see CR 603.10a), so a permanent exiled with them sees them all. The batch
/// is one occurrence of the event, from however many zones (see [CR 603.2c]): "An ability
/// triggers only once each time its trigger event occurs." A token is no card (see CR 111.6), but
/// a merged permanent that is one may have a card under it. Exiling a token triggers only
/// [`TriggerEvent::PermanentOrCardPutIntoExile`], which is said of permanents too.
///
/// An ability that does not say "one or more" ([`vellum_card::Trigger::exiled_from_battlefield`])
/// triggers for each permanent of the batch apart, each token of a stack included, as the same
/// rule goes on: "However, it can trigger repeatedly if one event contains multiple occurrences."
///
/// `exiled` gives each object of the batch that goes to exile and the zone it leaves. "Your
/// library" and "your graveyard" are the zones of the cards' owner, whoever exiles them
/// ([`super::graveyard::owner`]), and in the shared-deck format they are every player's.
///
/// "That many" is how many matching cards that one occurrence exiles (see [CR 603.2c]). It is
/// counted here, so that the number stands even if one of them leaves exile before the ability
/// resolves ([`vellum_card::Ability::counts_exiled`]).
///
/// An ability whose effect names the batch carries the cards of all of it, as the objects they
/// become in exile ([`State::carry_arriving`]; see [CR 400.7e]): "Abilities that trigger when an
/// object moves from one zone to another ... can find the new object that it became in the zone
/// it moved to when the ability triggered, if that zone is a public zone."
///
/// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn match_batched_exiles<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
) -> Result<(), Full> {
    if exiled.clone().next().is_none() {
        return Ok(());
    }
    super::visit_kind(
        s,
        t,
        EventKind::PutIntoExile,
        &mut |s, trigger, of, words| {
            let (TriggerEvent::PutIntoExile { from: zones }
            | TriggerEvent::PermanentOrCardPutIntoExile { from: zones }) = trigger.event
            else {
                return Ok(());
            };
            let tokens = matches!(
                trigger.event,
                TriggerEvent::PermanentOrCardPutIntoExile { .. }
            );
            let source = of.source.map(|source| source.slot);
            let matching = |s: &State<L>, slot: L::Slot, from: Zone| {
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source,
                    controller: of.controller.seat(),
                };
                let (object, you) = (s.object_ref(slot), of.controller.seat());
                zones.contains(from)
                    && (tokens || cards_of(s, slot).next().is_some())
                    && super::graveyard::owner(s, object, you, true)
                        .is_some_and(|owner| s.is_for(&trigger.whose, owner, you))
                    && subject.matches(object, || {
                        words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
                    })
            };
            let names_batch = super::ability(t, &of).names_exiled_batch();
            // Of all it is about, any permanent may be what an effect asks of the cause.
            let mut caused = Caused::Otherwise;
            if trigger.batched && t.can(Capability::LeavingCausesAgain) {
                let left = (exiled.clone())
                    .filter(|&(slot, from)| from == Zone::Battlefield && matching(s, slot, from));
                let left = left.map(|(slot, _)| (slot, Zone::Exile));
                caused = Caused::leaving_together(trigger, left);
            }
            for (slot, from) in exiled.clone() {
                if !matching(s, slot, from) {
                    continue;
                }
                let object = s.object_ref(slot);
                let mut info = TriggerInfo::new(Some(object), s.controller(slot), L::Count::ZERO);
                if !trigger.batched {
                    let caused = Caused::leaving(trigger, object, Zone::Exile);
                    let about = (&trigger.subject, object);
                    let triggered = super::zone_batch::queue_for_each_permanent(
                        s, t, of, info, words, about, caused,
                    )?;
                    if triggered && let Some(permanent) = s.permanent(object) {
                        s.record_last_known(t, permanent)?;
                    }
                    continue;
                }
                if super::ability(t, &of).counts_exiled() {
                    let cards = (exiled.clone())
                        .filter(|&(slot, from)| matching(s, slot, from))
                        .fold(0, |sum, (slot, _)| sum + cards_of(s, slot).count() as u64);
                    info.amount = L::Count::try_from_u64(cards).ok_or(Full::here())?;
                }
                if names_batch {
                    let mut cards = Bitboard::EMPTY;
                    for (slot, from) in exiled.clone() {
                        if matching(s, slot, from) {
                            cards_of(s, slot).for_each(|card| cards.insert(card));
                        }
                    }
                    // A group nothing comes to name, where the ability does not trigger after all,
                    // is forgotten at the next priority.
                    info = s.carry_arriving(info, cards)?;
                }
                let triggered =
                    super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
                if triggered && let Some(permanent) = s.permanent(object) {
                    s.record_last_known(t, permanent)?;
                }
                // Whether it triggers depends on nothing of the one object that matched, but an
                // ability that carries the batch has claimed all of it already.
                if triggered || names_batch {
                    break;
                }
            }
            Ok(())
        },
    )
}

/// Matches each "whenever a spell or ability [by] control causes one or more cards to be exiled from
/// [whose] library" listener against `cards`, those that a resolving spell or ability `by` controls
/// is about to exile from libraries. The cards of each library are an event
/// of their own (see [CR 603.2c]): "However, it can trigger repeatedly if one event contains
/// multiple occurrences." So each opponent exiling a card triggers it once for each opponent, and
/// the ability carries that library's cards as the objects they become ([`State::carry_arriving`]).
///
/// A card of a shared library is in every player's, so it leaves the library of the first player
/// that the trigger names ([`super::graveyard::departure`] reads a shared graveyard so).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_exiled_from_library<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    super::visit_kind(
        s,
        t,
        EventKind::PutIntoExile,
        &mut |s, trigger, of, words| {
            let you = of.controller.seat();
            let TriggerEvent::ExiledFromLibrary { by: whose_effect } = trigger.event else {
                return Ok(());
            };
            if !s.is_for(&whose_effect, by, you) {
                return Ok(());
            }
            for player in s.players_in_turn_order(s.players()) {
                if !s.is_for(&trigger.whose, player, you) {
                    continue;
                }
                let shared = s.shares_zones();
                let theirs = cards.filter(|slot| shared || s.object(slot).owner() == Some(player));
                if theirs.is_empty() {
                    continue;
                }
                let count = L::Count::try_from_u64(s.unstacked(theirs).count().into())
                    .ok_or_else(Full::here)?;
                let info = TriggerInfo::new(None, player, count);
                let info = s.carry_arriving(info, theirs)?;
                super::zone_batch::queue_batched_zone_trigger(
                    s,
                    t,
                    of,
                    info,
                    words,
                    Caused::Otherwise,
                )?;
                if shared {
                    break;
                }
            }
            Ok(())
        },
    )
}

/// Matches each "whenever one or more cards are put into exile from your hand or a spell or ability
/// you control exiles one or more permanents from the battlefield" listener against `exiled`, the
/// objects of one event that go to exile, each with the zone it leaves and who controls the spell or
/// ability whose instruction or replacement effect exiles it, if one does. They have not moved, so a
/// permanent exiled with others sees them all (see CR 603.10a).
///
/// The event is one occurrence however many objects either half is about (see [CR 603.2c]): "An
/// ability triggers only once each time its trigger event occurs." Its number is how many there are,
/// each token of a stack apart and a merged permanent once.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_exiled_from_hand_or_by<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled: &(impl Iterator<Item = (L::Slot, Zone, Option<Seat>)> + Clone),
) -> Result<(), Full> {
    if exiled.clone().next().is_none() {
        return Ok(());
    }
    super::visit_kind(
        s,
        t,
        EventKind::PutIntoExile,
        &mut |s, trigger, of, words| {
            if trigger.event != TriggerEvent::ExiledFromHandOrByYou {
                return Ok(());
            }
            let you = of.controller.seat();
            let (mut count, mut cards) = (0, Bitboard::EMPTY);
            for (slot, from, by) in exiled.clone() {
                if from == Zone::Hand && s.object(slot).owner() == Some(you) {
                    count += 1;
                } else if from == Zone::Battlefield && by == Some(you) {
                    count += s.multiplicity(slot);
                } else {
                    continue;
                }
                cards_of(s, slot).for_each(|card| cards.insert(card));
            }
            if count == 0 {
                return Ok(());
            }
            let count = L::Count::try_from_u64(count).ok_or_else(Full::here)?;
            let mut info = TriggerInfo::new(None, you, count);
            if super::ability(t, &of).names_exiled_batch() {
                info = s.carry_arriving(info, cards)?;
            }
            let caused = if t.can(Capability::LeavingCausesAgain) {
                let left = (exiled.clone())
                    .filter(|&(_, from, by)| from == Zone::Battlefield && by == Some(you))
                    .map(|(slot, ..)| (slot, Zone::Exile));
                Caused::leaving_together(trigger, left)
            } else {
                Caused::Otherwise
            };
            super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
            Ok(())
        },
    )
}

/// The cards that represent the object in `slot`: its own, and those under a merged permanent.
/// A token is no card (see CR 111.6), and neither is a copy of a spell on the stack.
pub(crate) fn cards_of<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
) -> impl Iterator<Item = L::Slot> + '_ {
    std::iter::once(slot)
        .chain(s.pile(slot))
        .filter(|&slot| !s.object(slot).is_token() && !L::TOKEN_POOL.contains(slot))
}
