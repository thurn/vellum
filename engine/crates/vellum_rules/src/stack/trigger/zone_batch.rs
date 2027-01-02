//! Matching "one or more" zone-change triggers: graveyard arrivals and entries after a batch
//! moves, and queueing for those that look back as well.
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.

use vellum_kernel::Number as _;
use vellum_kernel::listener::ClassifiedTrigger;
use vellum_kernel::stacks::TriggerBatch as _;

use super::times::Caused;
use super::{ability, graveyard, subject::MatchSubject, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Limit, Node, Objects, Subject, Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{
    AbilityRef, ObjectRef, PendingTrigger, State, TriggerInfo, TriggeredAbility, Zone,
};
use crate::table::{Capability, GameTable};
use vellum_card::{Types, ZoneMoves};

/// Matches each "one or more cards are put into" listener against all the cards that
/// reached the graveyard after replacements. It fires once if any matches (see [CR 603.2c]):
/// "An ability triggers only once each time its trigger event occurs." The listener sees
/// the game after the event, as other graveyard arrival triggers do (see CR 603.10).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_batched_graveyard<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moved: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
    putters: &[(L::Slot, Seat)],
) -> Result<(), Full> {
    if moved.clone().next().is_none() {
        return Ok(());
    }
    visit_kind(
        s,
        t,
        EventKind::PutIntoGraveyard,
        &mut |s, trigger, of, words| {
            if !trigger.batched {
                return Ok(());
            }
            let Ok(ClassifiedTrigger::PutIntoGraveyard { from: origin }) =
                ClassifiedTrigger::of(trigger)
            else {
                return Ok(());
            };
            let def = ability(t, &of);
            let counts_types = def.counts_card_types_of_the_batch();
            let (names_batch, counts_batch, first_only) = (
                names_the_batch(def),
                def.counts_put_into_graveyard(),
                def.limit() == Limit::FirstTimeEachTurn,
            );
            let mut named = Bitboard::EMPTY;
            let mut first_match = None;
            let mut silenced = Bitboard::EMPTY;
            let listener = Arrivals {
                trigger,
                of,
                words,
                putters,
                count_silenced: first_only,
            };
            let mut arrival = |s: &mut State<L>, slot: L::Slot, from: Zone| {
                if !origin.contains(from) {
                    return (None, false);
                }
                let (info, claimed, silent) = listener.arrival(s, t, slot, from);
                if silent && info.is_some() {
                    silenced.insert(slot);
                }
                (info.filter(|_| !silent), claimed)
            };
            // Of all it is about, any permanent that died may be what an effect asks of the cause.
            let mut died = Bitboard::EMPTY;
            if t.can(Capability::LeavingCausesAgain) {
                for (slot, _) in moved.clone().filter(|&(_, from)| from == Zone::Battlefield) {
                    let (info, claimed) = arrival(s, slot, Zone::Battlefield);
                    if claimed {
                        s.disown(slot);
                    }
                    if info.is_some() {
                        died.insert(slot);
                    }
                }
            }
            let caused = if died.is_empty() {
                Caused::Otherwise
            } else {
                Caused::Died(died)
            };
            for (slot, from) in moved.clone() {
                let (info, claimed) = arrival(s, slot, from);
                if names_batch || counts_batch || first_only {
                    if let Some(info) = info {
                        named.insert(slot);
                        first_match.get_or_insert(info);
                    }
                    if claimed {
                        s.disown(slot);
                    }
                    continue;
                }
                let matched =
                    info.map(|info| queue_batched_zone_trigger(s, t, of, info, words, caused));
                if claimed {
                    s.disown(slot);
                }
                if matched.transpose()?.unwrap_or(false) {
                    break;
                }
            }
            if let Some(mut info) = first_match {
                if first_only
                    && !first_arrivals_this_turn(s, t, def, of.controller.seat(), named | silenced)
                {
                    return Ok(());
                }
                if names_batch {
                    // A group nothing comes to name, where the ability does not trigger after
                    // all, is forgotten at the next priority.
                    info = s.carry(info, named)?;
                }
                if counts_batch {
                    info.amount = super::fires::counted(s, named)?;
                }
                if counts_types {
                    let types = named
                        .one_per_stack()
                        .fold(Types::NONE, |types, slot| types.union(s.types(t, slot)));
                    info.amount = L::Count::try_from_u64(types.0.count_ones().into())
                        .ok_or_else(Full::here)?;
                }
                queue_batched_zone_trigger(s, t, of, info, words, caused)?;
            }
            Ok(())
        },
    )
}

/// One "one or more cards are put into a graveyard" ability listening to a batch.
struct Arrivals<'a, L: Layout> {
    trigger: &'a Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    words: Option<Words>,
    putters: &'a [(L::Slot, Seat)],
    /// Whether an arrival that a silenced death hides still counts, as one does for "for the
    /// first time each turn".
    count_silenced: bool,
}

impl<L: Layout> Arrivals<'_, L> {
    /// What the trigger keeps of the card in `slot`, which arrived from `from`, if it is about
    /// it; whether the player who put the card into the shared graveyard has claimed it for the
    /// match; and whether a silenced death hides the arrival from the trigger.
    fn arrival(
        &self,
        s: &mut State<L>,
        t: &GameTable,
        slot: L::Slot,
        from: Zone,
    ) -> (Option<TriggerInfo<L>>, bool, bool) {
        let (of, trigger) = (self.of, self.trigger);
        let silent = super::times::arrival_is_silent(s, t, slot, from, trigger);
        if silent && !self.count_silenced {
            return (None, false, true);
        }
        let object = s.object_ref(slot);
        // The shared graveyard has no owner. Match with the player who put the card there, just
        // as ordinary graveyard arrival triggers do.
        let putter = (self.putters.iter())
            .find_map(|&(moved, player)| (moved == slot).then_some(player))
            .filter(|_| !s.has_owner(slot));
        if let Some(player) = putter {
            if of.source == Some(object) && of.controller.seat() != player {
                return (None, false, silent);
            }
            s.claim(slot, player);
        }
        let source = of.source.map(|source| source.slot);
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller: of.controller.seat(),
        };
        let info = graveyard::arrival(s, object, &trigger.whose, &subject, || {
            (self.words).unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
        });
        (info, putter.is_some(), silent)
    }
}

/// Whether `batch`, the cards that just arrived in `you`'s graveyard, is all that `ability`'s
/// count of such arrivals holds this turn, so that they arrived "for the first time each turn".
/// The count is kept from the start of each turn, so arrivals before the ability's object was on
/// the battlefield count too. A count at one time is compared with the batch at the same time:
/// the move that raised it is the one being matched.
#[cold]
#[inline(never)]
fn first_arrivals_this_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: &Ability,
    you: Seat,
    batch: Bitboard<L::Slot>,
) -> bool {
    let arrivals = ability.trigger().and_then(Trigger::first_arrivals);
    arrivals.is_some_and(|cards| {
        let counted = ZoneMoves::put_into_graveyard(cards, None);
        let arrived = i64::try_from(s.each_token(batch).count()).unwrap_or(i64::MAX);
        s.moves_matching(t, &counted, you).to_i64() <= arrived
    })
}

/// Whether `ability` is a "one or more cards are put into a graveyard" trigger, or a "you discard
/// one or more cards" one, whose effect names those cards ([`Objects::TriggeredOn`]), as "put them onto the battlefield" does. Such
/// an ability carries every card that matched, as a group, and one that has left the graveyard
/// since stays where it is (see [CR 400.7]): "An object that moves from one zone to another
/// becomes a new object with no memory of, or relation to, its previous existence."
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[cold]
#[inline(never)]
pub(crate) fn names_the_batch(ability: &Ability) -> bool {
    let batched = ability.trigger().is_some_and(|trigger| {
        trigger.batched
            && matches!(
                trigger.event,
                TriggerEvent::PutIntoGraveyard { .. }
                    | TriggerEvent::PutIntoGraveyardFrom(_)
                    | TriggerEvent::Discards
                    | TriggerEvent::DiscardedByOpponent
            )
    });
    let mut names = false;
    if batched {
        ability.walk(&mut |node| {
            names |= matches!(node, Node::Objects(Objects::TriggeredOn));
        });
    }
    names
}

/// Whether an ability that may trigger says "one or more permanents enter", so that permanents
/// that enter together are another event than permanents that enter in turn.
/// Whether any permanent listens for "one or more permanents enter", or has a targeted enters
/// trigger that may resolve between copies (so creating tokens in one batch would let players
/// target before earlier triggers tap or remove permanents).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed ability referenced by the trigger"
)]
pub(crate) fn hears_entries_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
) -> Result<bool, Full> {
    let mut hears = false;
    if t.listens_anywhere().hears(EventKind::Enters) {
        visit_kind(s, t, EventKind::Enters, &mut |_, trigger, of, _| {
            let targeted = match of.ability.face_ability() {
                Some(vellum_card::FaceAbility::Own(index)) => t
                    .def(of.card)
                    .face(of.face)
                    .abilities
                    .get(index.index())
                    .is_some_and(|ability| !ability.targets().is_empty()),
                _ => false,
            };
            hears |= trigger.is_batched_entry() || targeted;
            Ok(())
        })?;
    }
    Ok(hears)
}

/// Matches each "one or more permanents enter" ability against all the permanents one event put
/// onto the battlefield, after all of them are there, so an ability among them sees the others
/// and itself. It fires once if any matches (see [CR 603.2c]): "An ability triggers only once
/// each time its trigger event occurs." `arrived` gives each permanent and the zone it came
/// from, which "if one or more of them entered from exile or was cast from exile" reads, and
/// `played` says that they are the one land a player just played, which "enter without being
/// played" leaves out (see CR 305.4).
///
/// An ability whose effect names them carries all of them ([`State::carry_entrants`]), or, with
/// such an "if", those that came from the zone. One that asks what was spent to cast them keeps the
/// sum over all of them as its amount ([`vellum_card::PaidAmount::ManaSpentOnEntrants`]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_batched_entering<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    arrived: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
    played: bool,
) -> Result<(), Full> {
    visit_kind(s, t, EventKind::Enters, &mut |s, trigger, of, words| {
        if !trigger.is_batched_entry() || played && trigger.event == TriggerEvent::EntersUnplayed {
            return Ok(());
        }
        let origin = if let TriggerEvent::EntersFromOrCastFrom(zone) = trigger.event {
            Some(zone)
        } else {
            None
        };
        // "If they entered or were cast from a graveyard, create a token that's a copy of one of
        // them": the permanents that came from elsewhere are not among "them".
        let named_from = origin
            .filter(|_| t.can(Capability::CarriesEntrants) && ability(t, &of).names_entrants());
        let source = of.source.map(|source| source.slot);
        let controller = of.controller.seat();
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller,
        };
        let matching = arrived.clone().filter(|&(slot, from)| {
            named_from.is_none_or(|zone| super::entered::came_from(s, slot, from, zone))
                && !super::times::is_silent(s, t, slot)
                && !super::times::is_silent_to(s, t, slot, of.source)
                && subject.matches(s.object_ref(slot), || {
                    words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
                })
        });
        if origin.is_some_and(|zone| {
            !(matching.clone()).any(|(slot, from)| super::entered::came_from(s, slot, from, zone))
        }) {
            return Ok(());
        }
        let mut entered = matching.map(|(slot, _)| slot);
        let Some(first) = entered.next() else {
            return Ok(());
        };
        // Any one of them may be what an effect asks of the cause.
        let mut all = Bitboard::single(first);
        entered.for_each(|slot| all.insert(slot));
        let object = s.object_ref(first);
        let mut info = TriggerInfo::new(Some(object), controller, L::Count::ZERO);
        let mut of = of;
        if t.can(Capability::AbilityTriggers) {
            let own = of.source.filter(|source| all.contains(source.slot));
            let entrant = super::caused::entrant(trigger, of.source, own.unwrap_or(object));
            of.controller.note_entering(entrant);
        }
        let a = ability(t, &of);
        if t.can(Capability::EntersReadingManaSpent) && a.reads_mana_spent_on_entrants() {
            info.amount = mana_spent_on(s, all)?;
        } else if t.can(Capability::CountsEntrants) && a.counts_entrants() {
            // "That many" counts the permanents in the event (see CR 603.2c above),
            // including each member of a token stack, even if they leave before resolution.
            info.amount = L::Count::try_from_u64(s.each_token(all).count()).ok_or(Full::here())?;
        }
        if t.can(Capability::CarriesEntrants) && a.names_entrants() {
            let times = times_now(s, t, of, info, words, Caused::Entering(all))?;
            if times != 0 {
                let info = s.carry_entrants(info, all)?;
                queue_for_each_source(s, t, of, info, words, times, None)?;
            }
        } else {
            queue_batched_zone_trigger(s, t, of, info, words, Caused::Entering(all))?;
        }
        Ok(())
    })
}

/// Matches each "cards are put into a library" listener against all non-token cards that entered
/// a library from another zone in this simultaneous move event (see [CR 400.7], [CR 603.2c], and
/// see [CR 700.1]). Reordering cards already in a library is excluded (`from != Zone::Library`). A
/// batched listener fires once per simultaneous move event even when cards enter multiple
/// libraries at once.
///
/// With `to` the command zone, each "is put into the command zone" listener instead
/// ([`TriggerEvent::PutIntoCommandZone`]), against the cards that entered that zone. The cards have
/// moved, so a permanent that left the battlefield with them hears nothing (see CR 603.10).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
/// [CR 700.1]: https://yawgatog.com/resources/magic-rules/#R7001
#[cold]
#[inline(never)]
pub(crate) fn match_put_into<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    to: Zone,
    moved: &(impl Iterator<Item = L::Slot> + Clone),
) -> Result<(), Full> {
    if moved.clone().next().is_none() {
        return Ok(());
    }
    visit_kind(
        s,
        t,
        EventKind::PutIntoLibrary,
        &mut |s, trigger, of, words| {
            let commanded = matches!(trigger.event, TriggerEvent::PutIntoCommandZone);
            if commanded != (to == Zone::Command) {
                return Ok(());
            }
            let source = of.source.map(|source| source.slot);
            let controller = of.controller.seat();
            for slot in moved.clone() {
                if s.object(slot).is_token() {
                    continue;
                }
                let player = match s.object(slot).owner() {
                    Some(owner) => {
                        if !s.is_for(&trigger.whose, owner, controller) {
                            continue;
                        }
                        owner
                    }
                    None if trigger.whose == crate::card::Players::EachPlayer => controller,
                    None => continue,
                };
                let object = s.object_ref(slot);
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source,
                    controller,
                };
                if !subject.matches(object, || {
                    words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
                }) {
                    continue;
                }
                let info = TriggerInfo::new(Some(object), player, L::Count::ZERO);
                let triggered =
                    queue_batched_zone_trigger(s, t, of, info, words, Caused::Otherwise)?;
                if trigger.batched && triggered {
                    break;
                }
            }
            Ok(())
        },
    )
}

/// The mana spent to cast the permanents in `slots`, all together. One that was not cast, and a
/// token, had none spent on it.
fn mana_spent_on<L: Layout>(s: &State<L>, slots: Bitboard<L::Slot>) -> Result<L::Count, Full> {
    let spent = s.each_token(slots).sum(|slot| s.mana_spent(slot).into());
    L::Count::try_from_u64(spent).ok_or(Full::here())
}

/// Queues one occurrence for each source permanent of a "one or more" ability, which `caused`
/// made trigger, if it triggers now ([`times_now`]). Returns whether it did.
pub(super) fn queue_batched_zone_trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
    words: Option<Words>,
    caused: Caused<L>,
) -> Result<bool, Full> {
    let times = times_now(s, t, of, info, words, caused)?;
    if times != 0 {
        queue_for_each_source(s, t, of, info, words, times, None)?;
    }
    Ok(times != 0)
}

/// [`queue_batched_zone_trigger`] for an ability about each permanent apart, which `caused`, the
/// event of `about` (its subject and the permanent), made trigger: each token of a stack is a permanent of its own, so the ability triggers
/// for each of them. One that triggers or acts only so often each turn does so once for each of
/// its source permanents. Returns whether it triggered.
pub(super) fn queue_for_each_permanent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
    words: Option<Words>,
    about: (&Subject, ObjectRef<L>),
    caused: Caused<L>,
) -> Result<bool, Full> {
    let times = times_now(s, t, of, info, words, caused)?;
    if times != 0 {
        let apart = (ability(t, &of).limit() == Limit::None).then_some(about);
        queue_for_each_source(s, t, of, info, words, times, apart)?;
    }
    Ok(times != 0)
}

/// How many times the "one or more" ability `of`, whose event has happened and which `caused`
/// made trigger, triggers for each of its source permanents: once and each additional time an
/// effect gives it, if its conditions hold, but no more often than it still may this turn. Those
/// of an ability with such a limit are recorded.
fn times_now<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
    words: Option<Words>,
    caused: Caused<L>,
) -> Result<u64, Full> {
    let pending = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    let a = ability(t, &of);
    if !crate::interpret::condition_holds_through(s, t, &pending, a, words) {
        return Ok(0);
    }
    let mut times = super::times::additional(s, t, &of, || caused) + 1;
    // "This ability triggers only once each turn", or twice, and "Do this only once each turn",
    // as for every other trigger.
    if t.can(Capability::AbilityUsedThisTurn) {
        if let Some(most) = a.limit().most_triggers() {
            times = super::limits::claim(s, t, &of, most, times)?;
        } else if a.limit() == crate::card::Limit::Once {
            times = super::limits::claim_once(s, &of, times)?;
        } else if a.limit() == crate::card::Limit::DoOnceEachTurn
            && !super::limits::action_not_taken(s, &of)
        {
            times = 0;
        }
    }
    Ok(times)
}

/// Queues the "one or more" ability `of` for each of its source permanents, as many `times` as it
/// triggers ([`times_now`]), and with `apart` for each of the permanents that stand in its slot.
fn queue_for_each_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
    words: Option<Words>,
    times: u64,
    apart: Option<(&Subject, ObjectRef<L>)>,
) -> Result<(), Full> {
    let mut pending = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    if L::Batch::SUPPORTED {
        let sources = of.source.map_or(1, |source| s.multiplicity(source.slot));
        let count = apart.map_or(sources, |(subject, object)| {
            super::times::pair_count(
                of.source,
                object,
                subject,
                sources,
                s.multiplicity(object.slot),
            )
        });
        // A lone permanent is not "another" to itself.
        let Some(batch) = L::Batch::of(count, sources > 1) else {
            return Ok(());
        };
        pending.batch = batch;
    }
    if let Some(words) = words {
        pending.words = Some(s.capture_ability_words(words)?);
    }
    for _ in 0..times {
        super::queue(s, t, pending)?;
    }
    Ok(())
}
