//! Triggered abilities that look back in time (see [CR 603.10a]): "Some zone-change triggers look
//! back in time. These are leaves-the-battlefield abilities, abilities that trigger when a player
//! sacrifices a permanent, abilities that trigger when a card leaves a graveyard". They are
//! matched before the objects of the event move.
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.
//!
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

use super::kept;
use super::subject::MatchSubject;
use super::times::Caused;
use super::{ability, enqueue_caused, of_permanent, other_zones};
use crate::card::{Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Entry, EventKind, Listens, Reason};
use crate::state::{
    AbilityRef, ObjectRef, PendingTrigger, RuleKind, State, TriggerInfo, TriggeredAbility, Zone,
};
use crate::table::{Capabilities, Capability, GameTable};

/// A card leaving a graveyard: its slot, the zone it goes to, why, and how it would enter.
type LeavingGraveyard<L> = (<L as Layout>::Slot, Zone, Reason, Entry<L>);

/// Matches abilities that look back in time and keeps the last-known information of
/// departing permanents their effects read ([`kept`]).
///
/// `leaving_graveyards` are the cards of the batch that leave a graveyard, each with the zone it
/// goes to, why and how it would enter the battlefield, read only in a game with an ability that triggers on one
/// ([`match_leaving_graveyards`]).
/// `exiled` are the objects of the batch that go to exile, each with the zone it leaves, read only
/// in a game with an ability that triggers on those ([`super::exiled::match_batched_exiles`]).
pub(crate) fn match_look_back<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)> + Clone,
    leaving_graveyards: impl Iterator<Item = LeavingGraveyard<L>> + Clone,
    exiled: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
) -> Result<(), Full> {
    let to = |(slot, to, _): (L::Slot, Zone, Reason)| (slot, to);
    if !s.delayed().is_empty() {
        crate::stack::delayed_triggers::fire_on_leaving(s, t, leaving.clone().map(to))?;
        super::delayed::match_leaving(s, t, leaving.clone())?;
    }
    if t.can_any(
        const {
            Capabilities::any_of([
                Capability::LooksBackOnLeaving,
                Capability::CopiesPermanentSource,
                Capability::ReadsTriggeringController,
                Capability::ReadsPaid,
                Capability::ReadsGranter,
                Capability::ReadsSourceStats,
                Capability::SharingTargets,
                Capability::ReadsDepartedHost,
                Capability::LeavingCausesAgain,
                Capability::LorePutBy,
                Capability::RemembersModes,
                Capability::ExploresAfterLeaving,
                Capability::ReadsChosen,
                Capability::ReadsModified,
                Capability::ReadsBlockingAtDeath,
                Capability::ReadsDepartedConvokers,
                Capability::WatchesActivations,
            ])
            .union(kept::MARKED_SOURCES)
        },
    ) || s.has_sheets()
    {
        if t.can(Capability::SharingTargets) {
            let cards = leaving_graveyards.clone().map(|(slot, ..)| slot);
            kept::keep_sharing_cards(s, t, cards)?;
        }
        if t.can(Capability::LooksBackOnLeaving) {
            if t.listens_anywhere().hears(EventKind::BecomesUnattached) {
                let left = leaving.clone().map(|(slot, _, _)| slot).collect();
                super::permanents::leaving(s, t, left)?;
            }
            match_leaving_triggers(s, t, leaving.clone())?;
            if t.can(Capability::BatchedZoneTriggers) {
                match_batched_leaving(s, t, &leaving)?;
            }
            if t.listens_anywhere().hears(EventKind::PutIntoExile) {
                super::exiled::match_batched_exiles(s, t, exiled)?;
            }
            if t.listens_anywhere().hears(EventKind::ExiledToCraft) {
                super::craft::match_exiled_while_activating(s, t, exiled)?;
            }
            if t.listens_anywhere().hears(EventKind::LeavesGraveyard) {
                if t.can(Capability::BatchedZoneTriggers) {
                    match_batched_leaving_graveyards(s, t, &leaving_graveyards)?;
                }
                match_leaving_graveyards(s, t, leaving_graveyards)?;
            }
        }
        kept::keep(s, t, leaving.map(to))?;
    }
    Ok(())
}

/// Matches the abilities that look back in time against the permanents of one event that are
/// about to leave the battlefield, each with the zone it goes to ([CR 603.10a]): "Some zone-change
/// triggers look back in time. These are leaves-the-battlefield abilities". For those
/// ([CR 603.10]), "the game “looks back in time” to determine if those abilities trigger, using
/// the existence of those abilities and the appearance of objects immediately prior to the
/// event." Every permanent of the event is still on the battlefield, so each permanent's
/// abilities are matched against each leaving one as it is now, the permanent's own and those of
/// the others leaving with it: two creatures that die together each see the other die.
///
/// Each leaving permanent that some ability triggered on keeps its last-known information
/// ([`State::record_last_known`]) for the abilities to read once it has left.
///
/// A permanent dies as it goes to a graveyard, whatever its types (see [CR 700.4]): "The term dies
/// means 'is put into a graveyard from the battlefield.'" A filter such as "a creature" is read
/// against the layer results, so a permanent that is no longer a creature does not die as one.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
fn match_leaving_triggers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)> + Clone,
) -> Result<(), Full> {
    let mask = Listens::LEAVING;
    if t.listens_away().intersects(mask) {
        other_zones::look_back_away(s, t, leaving.clone())?;
        if t.can(Capability::GivesTriggers) {
            other_zones::look_back_given(s, t, leaving.clone())?;
        }
        if t.listens_granted().intersects(mask) && !s.grant_rows().is_empty() {
            other_zones::look_back_granted(s, t, leaving.clone())?;
        }
    }
    if t.can(Capability::EmblemsLookBack) {
        other_zones::look_back_emblems(s, t, leaving.clone())?;
    }
    // In a game with mutate, a card under a merged permanent may listen where no permanent's
    // face does.
    let merges = t.can(Capability::Merges);
    if !t.listens_any().intersects(mask)
        || (!merges && !s.listening().unwrap_or(t.listens_any()).intersects(mask))
    {
        return Ok(());
    }
    for (left, to, reason) in leaving {
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            let what = s.definition(slot);
            let listens = what.may_listen(t);
            if !listens.intersects(mask) {
                continue;
            }
            let words = s.words_of(slot);
            let (card, face) = what.record(t);
            let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
            for kind in look_back_kinds(to, reason).filter(|&kind| listens.hears(kind)) {
                for l in t.listeners(card, face, kind) {
                    // CR 603.10: the game looks back to whether the ability existed just
                    // before the event, as the permanent is now.
                    if !l.trigger.batched && s.has_ability(slot, l.ability) {
                        let ability = TriggeredAbility::own(l.ability);
                        look_back(
                            s,
                            t,
                            l.trigger,
                            AbilityRef { ability, ..of },
                            &words,
                            Departure { object, to, reason },
                            false,
                        )?;
                    }
                }
            }
        }
        if merges {
            other_zones::look_back_merged(s, t, left, to, reason)?;
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// Matches each "one or more" listener against the whole set of departing permanents
/// before any moves (see CR 603.10a). The set is one trigger occurrence (see [CR 603.2c]):
/// "An ability triggers only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
fn match_batched_leaving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: &(impl Iterator<Item = (L::Slot, Zone, Reason)> + Clone),
) -> Result<(), Full> {
    for kind in [EventKind::Dies, EventKind::Leaves, EventKind::Sacrificed] {
        if !t.listens_anywhere().hears(kind)
            || !leaving
                .clone()
                .any(|(_, to, reason)| look_back_kinds(to, reason).any(|happened| happened == kind))
        {
            continue;
        }
        super::visit_kind(s, t, kind, &mut |s, trigger, of, words| {
            if !trigger.batched {
                return Ok(());
            }
            let controller = of.controller.seat();
            let source = of.source.map(|source| source.slot);
            // What leaves with its words changed reads as printed by the time the ability is put on
            // the stack.
            let words = words
                .or_else(|| (source.filter(|_| s.changes_text())).map(|slot| s.words_of(slot)));
            let is_one = |s: &State<L>, (slot, to, reason): (L::Slot, Zone, Reason)| {
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source,
                    controller,
                };
                look_back_kinds(to, reason).any(|happened| happened == kind)
                    && (kind == EventKind::Sacrificed || !super::death_is_silent(s, t, slot, to))
                    && goes_there(trigger, to)
                    && crate::filter::is_for(
                        &trigger.whose,
                        leaving_player(s, trigger, slot),
                        controller,
                    )
                    && subject.matches(s.object_ref(slot), || {
                        words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
                    })
            };
            if trigger.event == TriggerEvent::DiesTotalingPower {
                let dying = leaving.clone().filter(|&one| is_one(s, one));
                let dying = dying.map(|(slot, ..)| slot);
                if let Some((info, caused)) = super::total_power::of_dying(s, t, dying)? {
                    super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
                }
                return Ok(());
            }
            let names_batch = super::ability(t, &of).names_dying_batch();
            for (slot, to, reason) in leaving.clone() {
                if !is_one(s, (slot, to, reason)) {
                    continue;
                }
                let object = s.object_ref(slot);
                let mut info = leaving_info(s, trigger, object, L::Count::ZERO);
                // Of all it is about, any one may be what an effect asks of the cause.
                let caused = if t.can(Capability::LeavingCausesAgain) {
                    let matching = leaving.clone().filter(|&one| is_one(s, one));
                    Caused::leaving_together(trigger, matching.map(|(slot, to, _)| (slot, to)))
                } else {
                    Caused::leaving(trigger, object, to)
                };
                if names_batch {
                    // Carry the new graveyard object each matching dying card becomes (see
                    // CR 400.7e); tokens leave no card in the graveyard (see CR 111.6).
                    let mut cards = crate::bitboard::Bitboard::EMPTY;
                    for (slot, to, reason) in leaving.clone() {
                        if is_one(s, (slot, to, reason)) {
                            super::exiled::cards_of(s, slot).for_each(|card| cards.insert(card));
                        }
                    }
                    // A group nothing comes to name, where the ability does not trigger after all,
                    // is forgotten at the next priority.
                    info = s.carry_arriving(info, cards)?;
                }
                let triggered =
                    super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
                if triggered {
                    if let Some(permanent) = s.permanent(object) {
                        s.record_last_known(t, permanent)?;
                    }
                    break;
                }
                if names_batch {
                    break;
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// The kinds of event a permanent leaving the battlefield for `to` because of `reason` is part
/// of, in the order they are matched: it dies if it goes to a graveyard (see CR 700.4), it
/// leaves, and it is sacrificed if that is why it moves, wherever a replacement effect sends it
/// (see [CR 701.21a]): "To sacrifice a permanent, its controller moves it from the battlefield
/// directly to its owner's graveyard."
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
pub(super) fn look_back_kinds(to: Zone, reason: Reason) -> impl Iterator<Item = EventKind> {
    [
        (EventKind::Dies, to == Zone::Graveyard),
        (EventKind::Leaves, true),
        (EventKind::Sacrificed, reason == Reason::Sacrifice),
    ]
    .into_iter()
    .filter_map(|(kind, happened)| happened.then_some(kind))
}

/// A permanent about to leave the battlefield, the zone it goes to and why it moves.
#[derive(Clone, Copy)]
pub(super) struct Departure<L: Layout> {
    pub(super) object: ObjectRef<L>,
    pub(super) to: Zone,
    pub(super) reason: Reason,
}

/// Whether a permanent that leaves for `to` is one `trigger`, matched as it leaves, is about: "dies
/// or is put into exile", "dies or is put into the command zone", "leaves the battlefield without dying" and "is returned to hand" are
/// indexed with the departures and each hears only some of them.
#[inline]
fn goes_there(trigger: &Trigger, to: Zone) -> bool {
    if matches!(trigger.event, TriggerEvent::DiesOrExiled) {
        return matches!(to, Zone::Graveyard | Zone::Exile);
    }
    if matches!(trigger.event, TriggerEvent::DiesOrPutIntoCommandZone) {
        return matches!(to, Zone::Graveyard | Zone::Command);
    }
    if matches!(trigger.event, TriggerEvent::ReturnedToHand) {
        return to == Zone::Hand;
    }
    !matches!(trigger.event, TriggerEvent::LeavesWithoutDying) || to != Zone::Graveyard
}

/// "Your graveyard" asks for the owner (see CR 404.1), even when another player
/// controls the permanent. A sacrifice instead asks for its controller (see CR 701.21a).
fn leaving_player<L: Layout>(s: &State<L>, trigger: &Trigger, slot: L::Slot) -> crate::ids::Seat {
    if trigger.event.to_graveyard_from_battlefield() {
        s.object(slot).owner().expect("an owned permanent")
    } else {
        s.controller(slot)
    }
}

/// "That card" refers to the new object in the graveyard (see [CR 400.7e]): "Abilities
/// that trigger when an object moves from one zone to another ... can find the new object
/// that it became in the zone it moved to when the ability triggered".
///
/// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
fn leaving_info<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    left: ObjectRef<L>,
    amount: L::Count,
) -> TriggerInfo<L> {
    let object = if trigger.event.to_graveyard_from_battlefield() {
        s.moved_ref(left.slot)
    } else {
        left
    };
    TriggerInfo::new(Some(object), leaving_player(s, trigger, left.slot), amount)
}

/// `info` of the ability `of`, which triggers on a permanent that moves because of `reason`. It
/// says that the permanent is sacrificed if the ability asks
/// ([`vellum_card::Condition::Sacrificed`]), since only the move knows.
#[inline]
fn noting_sacrifice<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    reason: Reason,
    info: TriggerInfo<L>,
) -> TriggerInfo<L> {
    if reason == Reason::Sacrifice
        && (ability(t, of).condition()).is_some_and(vellum_card::Condition::asks_sacrificed)
    {
        info.sacrificed()
    } else {
        info
    }
}

/// Records the ability `of`, which looks back in time, if `left`, a permanent about to leave
/// the battlefield, is its trigger's subject as it is now ([`MatchSubject`]; see CR 603.10a). `words`
/// are those of its source. The trigger carries the permanent and the player who controls it,
/// who for a sacrifice is the player who sacrificed it (see CR 701.21a), and whom a sacrifice
/// trigger's players must include. An exploit trigger, indexed with the sacrifice triggers, waits
/// for no zone change ([`super::exploited`]). Any ability keeps `words` while a text change is in
/// force, since its source may be leaving with them, and a `granted` ability always keeps `words`, those of the
/// effect that grants it, for its resolution, as one matched as its event happens does
/// ([`super::fire_through`]).
pub(super) fn look_back<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    words: &Words,
    Departure {
        object: left,
        to,
        reason,
    }: Departure<L>,
    granted: bool,
) -> Result<(), Full> {
    // An exploit trigger is indexed under the sacrifice event too, but matches through
    // `super::exploited`; a sacrifice trigger hears only the players its `whose` names.
    let checks_player =
        trigger.event.is_sacrifice() || trigger.event.to_graveyard_from_battlefield();
    // "A creature enchanted player controls dies": whom the Aura with the ability is attached
    // to, read as the permanent leaves (see CR 603.10a).
    let heard = if trigger.whose == vellum_card::Players::Enchanted {
        of.source
            .and_then(|source| s.object(source.slot).enchanted_player())
            == Some(leaving_player(s, trigger, left.slot))
    } else {
        !checks_player
            || crate::filter::is_for(
                &trigger.whose,
                leaving_player(s, trigger, left.slot),
                of.controller.seat(),
            )
    };
    let exploit = matches!(
        trigger.event,
        TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_)
    );
    if exploit || !heard || !goes_there(trigger, to) {
        return Ok(());
    }
    if let TriggerEvent::SacrificedWhileCasting(keyword) = trigger.event
        && !crate::casting::is_casting_with(s, t, s.controller(left.slot), keyword)
    {
        return Ok(());
    }
    if matches!(trigger.event, TriggerEvent::HauntedCreatureDies)
        && of.source.and_then(|source| s.memos(source.slot).haunts()) != Some(left.slot)
    {
        return Ok(());
    }
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source: of.source.map(|source| source.slot),
        controller: of.controller.seat(),
    };
    if !subject.matches_dying(left, words)
        || (!trigger.event.is_done_to_a_permanent() && super::death_is_silent(s, t, left.slot, to))
    {
        return Ok(());
    }
    let batch = if L::Batch::SUPPORTED {
        let batch = if trigger.delayed {
            super::times::delayed_batch(s, subject.subject, of.source, left)
        } else {
            super::times::look_back_batch(s, subject.subject, of.source, left)
        };
        let Some(batch) = batch else {
            return Ok(());
        };
        batch
    } else {
        Default::default()
    };
    if of.source == Some(left) {
        of = with_departing_costs(s, t, of, left);
    }
    let x = s.x_of(left.slot);
    let x = if x.is_zero() || !ability(t, &of).delays_over_trigger() {
        L::Count::ZERO
    } else {
        // A delayed ability it makes may copy the permanent, and the X that an X/X token's size
        // is goes with the token as it leaves (see CR 707.2).
        crate::zones::tokens::inherited(t, s.copiable(left.slot), s.inherited(left.slot)).x
    };
    let x = if t.can(Capability::CountsFormerAttachments) {
        super::attached::counted(s, t, &of, left.slot, words)?.unwrap_or(x)
    } else {
        x
    };
    let info = leaving_info(s, trigger, left, x);
    let mut info = noting_sacrifice(t, &of, reason, info);
    if t.can(Capability::Haunts)
        && s.has_piles()
        && ability(t, &of).is_haunt_permanent()
        && s.pile(left.slot).next().is_some()
    {
        info = s.carry(
            info,
            s.with_piles(crate::bitboard::Bitboard::single(left.slot)),
        )?;
    }
    // Its source reads as printed once it is a card in another zone, before the ability is put on
    // the stack.
    let words = if granted || s.changes_text() {
        Some(s.capture_ability_words(*words)?)
    } else {
        None
    };
    let pending = PendingTrigger {
        of,
        info,
        words,
        batch,
    };
    if trigger.delayed {
        // No permanent has it, so nothing makes "a triggered ability of" one trigger again.
        return super::enqueue_reflexive(s, t, pending);
    }
    enqueue_caused(s, t, pending, Caused::leaving(trigger, left, to))
}

/// `of`, an ability of `left` that triggers as it leaves the battlefield, carrying the costs
/// `left`'s spell was cast with, which it remembers until it moves: a condition such as blitz's
/// "When this permanent is put into a graveyard from the battlefield, draw a card", which it has
/// "as long as this permanent's blitz cost was paid" (see CR 702.152a), is asked of the
/// permanent as it last existed on the battlefield (see CR 603.10a). A face with no casting
/// option pays nothing to ask.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the ability is of"
)]
fn with_departing_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: AbilityRef<L, TriggeredAbility>,
    left: ObjectRef<L>,
) -> AbilityRef<L, TriggeredAbility> {
    if t.def(of.card).face(of.face).casting.is_empty() || of.controller.cast_costs().is_some() {
        return of;
    }
    let paid = s.memos(left.slot).iter().find_map(|memo| {
        if let vellum_kernel::memos::Memo::Paid(paid) = memo {
            Some(paid)
        } else {
            None
        }
    });
    paid.map_or(of, |paid| AbilityRef {
        controller: of.controller.with_cast_costs(paid),
        ..of
    })
}

/// Keeps the last-known information of `left`, a permanent about to leave the battlefield, if
/// some ability triggered on it: if more than the `waiting` triggers from before it now wait.
pub(super) fn keep_last_known<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    left: ObjectRef<L>,
    waiting: usize,
) -> Result<(), Full> {
    if s.triggers().len() > waiting
        && let Some(permanent) = s.permanent(left)
    {
        s.record_last_known(t, permanent)?;
    }
    Ok(())
}

/// Matches the abilities that trigger when a card leaves a graveyard against each card of the
/// batch that does, before any of them moves (see CR 603.10a), so each is matched as it is in
/// the graveyard: a card that says "whenever a card leaves your graveyard" sees itself leave.
/// Each event is matched as any other is, on the battlefield, in the other zones, on emblems and
/// on designations ([`super::match_kind`]). Out of line: only a game with such an ability looks.
#[cold]
#[inline(never)]
fn match_leaving_graveyards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = LeavingGraveyard<L>>,
) -> Result<(), Full> {
    for (slot, to, _reason, entry) in leaving {
        let e = crate::replacement::event::MatchedEvent::LeavesGraveyard {
            object: s.object_ref(slot),
            to,
            multiplicity: Default::default(),
            face: entry.face,
            under: entry
                .controller
                .filter(|&under| s.object(slot).owner() != Some(under)),
        };
        super::match_kind(s, t, &e)?;
    }
    Ok(())
}

/// Queues the "one or more cards leave a graveyard" ability that reads the greatest mana value
/// among those cards: it carries the greatest of the mana values that the matching cards of the
/// batch have in the graveyard (see CR 603.10a).
#[cold]
#[inline(never)]
fn carry_greatest_mana_value<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, of, words): (&Trigger, AbilityRef<L, TriggeredAbility>, Option<Words>),
    leaving: &(impl Iterator<Item = LeavingGraveyard<L>> + Clone),
    caused: Caused<L>,
) -> Result<(), Full> {
    let source = of.source.map(|source| source.slot);
    let mut first_match = None;
    let mut greatest = 0;
    for (slot, ..) in leaving.clone() {
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller: of.controller.seat(),
        };
        let object = s.object_ref(slot);
        if let Some(info) = super::graveyard::departure(s, object, &trigger.whose, &subject, || {
            words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
        }) {
            first_match.get_or_insert(info);
            greatest = greatest.max(s.mana_value(t, slot));
        }
    }
    if let Some(mut info) = first_match {
        info.amount = L::Count::try_from_u64(greatest).ok_or(Full::here())?;
        super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
    }
    Ok(())
}

/// What the cards `trigger` is about, among those leaving a graveyard, cause by entering the
/// battlefield, which only a game with an effect that has abilities trigger again asks.
fn arrivals<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (trigger, of, words): (&Trigger, &AbilityRef<L, TriggeredAbility>, Option<Words>),
    leaving: &(impl Iterator<Item = LeavingGraveyard<L>> + Clone),
) -> Caused<L> {
    let mut caused = Caused::Otherwise;
    if t.rules_of(RuleKind::TriggersAgain).is_empty() {
        return caused;
    }
    let source = of.source.map(|source| source.slot);
    for (slot, to, _reason, entry) in leaving.clone() {
        if to != Zone::Battlefield {
            continue;
        }
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller: of.controller.seat(),
        };
        let object = s.object_ref(slot);
        let words = || words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
        if super::graveyard::departure(s, object, &trigger.whose, &subject, words).is_some() {
            let under = entry
                .controller
                .filter(|&under| s.object(slot).owner() != Some(under));
            caused = caused.arriving(slot, entry.face, under);
        }
    }
    caused
}

/// Matches each "one or more cards leave a graveyard" listener against all the cards of the batch
/// that leave one, before any of them moves (see CR 603.10a). It triggers once if any matches,
/// whatever zones they go to (see [CR 603.2c]): "An ability triggers only once each time its
/// trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
fn match_batched_leaving_graveyards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: &(impl Iterator<Item = LeavingGraveyard<L>> + Clone),
) -> Result<(), Full> {
    if leaving.clone().next().is_none() {
        return Ok(());
    }
    super::visit_kind(
        s,
        t,
        EventKind::LeavesGraveyard,
        &mut |s, trigger, of, words| {
            if !trigger.batched {
                return Ok(());
            }
            let source = of.source.map(|source| source.slot);
            let caused = arrivals(s, t, (trigger, &of, words), leaving);
            if t.can(Capability::CarriesCardsThatLeftGraveyard)
                && let Some(matching) = super::ability(t, &of).copy_card_that_left_filter()
            {
                let mut first_match = None;
                let mut cards: Vec<L::Card> = Vec::new();
                let controller = of.controller.seat();
                let resolved_words =
                    words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
                for (slot, ..) in leaving.clone() {
                    let subject = MatchSubject {
                        state: s,
                        table: t,
                        subject: &trigger.subject,
                        source,
                        controller,
                    };
                    let object = s.object_ref(slot);
                    if let Some(info) =
                        super::graveyard::departure(s, object, &trigger.whose, &subject, || {
                            resolved_words
                        })
                    {
                        first_match.get_or_insert(info);
                        let card = s.card_really_is(slot);
                        if !cards.contains(&card)
                            && vellum_kernel::filter::matches_outside(
                                &matching,
                                t.def(card),
                                controller,
                                &resolved_words,
                                0,
                            )
                        {
                            cards.push(card);
                        }
                    }
                }
                if let Some(mut info) = first_match {
                    if !cards.is_empty() {
                        info = s.carry_printed_cards(info, &cards)?;
                    }
                    super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
                }
                return Ok(());
            }
            if super::ability(t, &of).reads_greatest_moved_mana_value() {
                return carry_greatest_mana_value(s, t, (trigger, of, words), leaving, caused);
            }
            for (slot, ..) in leaving.clone() {
                let subject = MatchSubject {
                    state: s,
                    table: t,
                    subject: &trigger.subject,
                    source,
                    controller: of.controller.seat(),
                };
                let object = s.object_ref(slot);
                let info = super::graveyard::departure(s, object, &trigger.whose, &subject, || {
                    words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
                });
                if let Some(info) = info
                    && super::zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?
                {
                    break;
                }
            }
            Ok(())
        },
    )
}
