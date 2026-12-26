//! How many times a trigger triggers on one event: once, or once for each occurrence the
//! event holds.
//!
//! Implements: none. The trigger module declares the rules of occurrences and additional times.

use super::draw;
use crate::bitboard::Bitboard;
use crate::card::{Subject, Trigger, TriggerEvent};
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Recipient};
use crate::state::{AbilityRef, LastKnown, PendingTrigger, RuleKind, TriggeredAbility, Zone};
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_card::{DamageTaker, Dealing, Filter, Governed, TriggerCause, TriggerSources, Types};
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};

/// How many times a trigger that fires on `e` triggers: for a draw event, as many as the cards it
/// matches ([`draw::times`]) ([CR 603.2c]): "An ability triggers only once each time its trigger
/// event occurs. However, it can trigger repeatedly if one event contains multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(super) fn times<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    e: &MatchedEvent<L>,
) -> u8 {
    match *e {
        MatchedEvent::Draw { player, cards } => draw::times(
            s,
            t,
            trigger,
            player,
            vellum_kernel::UnsignedNumber::to_u8_saturating(cards),
        ),
        // "Whenever a +1/+1 counter is put on": once for each counter, unless it says "one or
        // more".
        MatchedEvent::CountersPut { count, .. } if !trigger.batched => {
            vellum_kernel::UnsignedNumber::to_u8_saturating(count)
        }
        // A token stack's lifelink is a life gain event for each token (see CR 702.15e), and a
        // batched stack entry a copy for each copy it stands for.
        MatchedEvent::LifeGained { events: n, .. } | MatchedEvent::Copied { copies: n, .. } => {
            vellum_kernel::UnsignedNumber::to_u8_saturating(n)
        }
        MatchedEvent::Enters { .. }
        | MatchedEvent::Attack { .. }
        | MatchedEvent::Block { .. }
        | MatchedEvent::Damage { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::Discard { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::PutIntoGraveyard { .. }
        | MatchedEvent::LeavesGraveyard { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::Transformed { .. }
        | MatchedEvent::DoorUnlocked { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::BecomesPlotted { .. }
        | MatchedEvent::FinalSagaChapter { .. }
        | MatchedEvent::PhasesIn { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::Unblocked { .. }
        | MatchedEvent::CountersRemoved { .. }
        | MatchedEvent::DealtDamage { .. }
        | MatchedEvent::Tapped { .. }
        | MatchedEvent::TappedTogether { .. }
        | MatchedEvent::ExcessDamage { .. }
        | MatchedEvent::UntappedInStep { .. }
        | MatchedEvent::Untapped { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::LifeLostExactly { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::CountersPut { .. }
        | MatchedEvent::CountersPutOnPlayer { .. }
        | MatchedEvent::CountersGotten { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::DieRolled { .. }
        | MatchedEvent::FlipWon { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. }
        | MatchedEvent::ManaAbilityResolved { .. }
        | MatchedEvent::ControlChanged { .. }
        | MatchedEvent::BecomesAttached { .. }
        | MatchedEvent::DealtTotal { .. } => 1,
    }
}

/// How many tokens the stack `object` is holds, or 1 for one object or one that has gone.
fn members<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> u64 {
    if s.is_current(object) {
        s.multiplicity(object.slot)
    } else {
        1
    }
}

/// What made an ability trigger, as far as an effect that has it trigger again may ask
/// ([`TriggerCause`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Caused<L: Layout> {
    /// None of the others.
    Otherwise,
    /// These permanents entered the battlefield at once: one, or for "one or more" all that the
    /// ability is about.
    Entering(Bitboard<L::Slot>),
    /// These permanents, still on the battlefield, are about to leave it at once: one, or for "one
    /// or more" all that the ability is about. Those in `dying` go to a graveyard.
    Leaving {
        dying: Bitboard<L::Slot>,
        away: Bitboard<L::Slot>,
    },
    /// These objects went from the battlefield to a graveyard at once, where they are now.
    Died(Bitboard<L::Slot>),
    /// Creatures were declared as attackers.
    Attacking,
    /// A player moved their venture marker into a room of their dungeon (see CR 309.4c).
    Room,
}

impl<L: Layout> Caused<L> {
    /// What caused `trigger` to trigger on `e`. A land played enters too, but "whenever a player
    /// plays a land" is caused by the playing.
    #[inline]
    pub(super) fn by(s: &State<L>, trigger: &Trigger, e: &MatchedEvent<L>) -> Self {
        if let MatchedEvent::Enters { object, .. } = *e
            && trigger.event != TriggerEvent::PlaysLand
            && s.is_current(object)
        {
            Caused::Entering(Bitboard::single(object.slot))
        } else if let MatchedEvent::PutIntoGraveyard { object, from, .. } = *e {
            Caused::arrived(object.slot, from)
        } else if let MatchedEvent::Attack { .. } = *e {
            // Only a declaration is this event (see CR 508.4), and only creatures are declared.
            Caused::Attacking
        } else {
            Caused::Otherwise
        }
    }

    /// What caused `trigger`, one that looks back in time, to trigger on the permanent `left`
    /// going to `to`. "Whenever you sacrifice a creature" is caused by the sacrifice and not by
    /// the creature dying (The Masamune's ruling).
    #[inline]
    pub(super) fn leaving(trigger: &Trigger, left: ObjectRef<L>, to: Zone) -> Self {
        Caused::leaving_together(trigger, std::iter::once((left.slot, to)))
    }

    /// The permanent in `slot`, still on the battlefield, going to a graveyard.
    pub(super) fn dying(slot: L::Slot) -> Self {
        Caused::Leaving {
            dying: Bitboard::single(slot),
            away: Bitboard::EMPTY,
        }
    }

    /// [`Caused::leaving`] for all the permanents `trigger` is about that leave at once, each with
    /// the zone it goes to.
    pub(super) fn leaving_together(
        trigger: &Trigger,
        left: impl Iterator<Item = (L::Slot, Zone)>,
    ) -> Self {
        if trigger.event == TriggerEvent::Sacrifices {
            return Caused::Otherwise;
        }
        let (mut dying, mut away) = (Bitboard::EMPTY, Bitboard::EMPTY);
        for (slot, to) in left {
            if to == Zone::Graveyard {
                dying.insert(slot);
            } else {
                away.insert(slot);
            }
        }
        Caused::Leaving { dying, away }
    }

    /// What the object in `slot`, which came to its graveyard from `from`, has caused.
    #[inline]
    pub(super) fn arrived(slot: L::Slot, from: Zone) -> Self {
        if from == Zone::Battlefield {
            Caused::Died(Bitboard::single(slot))
        } else {
            Caused::Otherwise
        }
    }

    /// What the permanent whose card is in `slot` was just before it went to the graveyard, which is
    /// kept in a game that asks ([`super::look_back::match_look_back`]).
    fn as_it_died(s: &State<L>, slot: L::Slot) -> Option<&LastKnown<L>> {
        let object = s.object_ref(slot);
        s.last_known_rows().iter().find(|row| {
            row.object().slot == object.slot
                && row.object().incarnation.wrapping_add(1) == object.incarnation
        })
    }

    /// Whether it is a creature dying, by what the permanent is just before it leaves or was
    /// then.
    fn is_a_creature_dying(self, s: &State<L>) -> bool {
        match self {
            Caused::Leaving { dying, .. } => {
                dying.any(|slot| s.derived(slot).types.contains(Types::CREATURE))
            }
            Caused::Died(cards) => cards.any(|slot| {
                Caused::as_it_died(s, slot)
                    .is_some_and(|row| row.derived.types.contains(Types::CREATURE))
            }),
            Caused::Entering(_) | Caused::Attacking | Caused::Room | Caused::Otherwise => false,
        }
    }

    /// Whether it is a permanent that `filter` accepts entering or leaving the battlefield, as
    /// said by the permanent `maker` that `you` control: the one that enters as it is now, and the
    /// one that leaves as it is or was just before (see CR 603.10a).
    fn moves_a(
        self,
        s: &State<L>,
        t: &GameTable,
        filter: &'static Filter,
        maker: L::Slot,
        you: Seat,
    ) -> bool {
        let words = s.words_of(maker);
        let now = |slot| filter.matches(s, t, slot, you, &words);
        match self {
            Caused::Entering(entered) => entered.any(now),
            Caused::Leaving { dying, away } => (dying | away).any(now),
            Caused::Died(cards) => cards.any(|slot| {
                Caused::as_it_died(s, slot).is_some_and(|row| {
                    let source = (slot, row);
                    crate::departed::departed_matches(s, t, *filter, source, you, &words)
                })
            }),
            Caused::Attacking | Caused::Room | Caused::Otherwise => false,
        }
    }

    /// Whether some effect in force has an ability trigger again because of a permanent leaving
    /// the battlefield as this one does ([`Governed::asks_of_leaving`]), whoever's ability it is.
    pub(super) fn is_asked_about(self, s: &State<L>, t: &GameTable) -> bool {
        makers(s, t, RuleKind::TriggersAgain).any(|(maker, id, you)| {
            let what = t.rule(id).what;
            what.asks_of_leaving()
                && matches!(what, Governed::TriggersAgain { cause, .. }
                    if self.is(s, t, cause, maker, you))
        })
    }

    /// Whether `cause` accepts it, as said by the permanent `maker` that `you` control.
    fn is(
        self,
        s: &State<L>,
        t: &GameTable,
        cause: TriggerCause,
        maker: L::Slot,
        you: Seat,
    ) -> bool {
        match (cause, self) {
            (TriggerCause::Any, _) | (TriggerCause::CreatureAttacking, Caused::Attacking) => true,
            (TriggerCause::PermanentEntering(filter), Caused::Entering(entered)) => {
                entered.any(|slot| filter.matches(s, t, slot, you, &s.words_of(maker)))
            }
            (TriggerCause::PermanentEnteringOrLeaving(filter), caused) => {
                caused.moves_a(s, t, filter, maker, you)
            }
            (TriggerCause::CreatureDying, caused) => caused.is_a_creature_dying(s),
            (TriggerCause::PermanentEntering(_) | TriggerCause::CreatureAttacking, _) => false,
        }
    }
}

/// Notes on the ability `of`, which `trigger` had trigger on `e`, that a permanent entering
/// caused that, if one did, for "whenever a permanent entering causes a triggered ability to
/// trigger" to read as the ability is put on the stack. A land played enters too, but "whenever a
/// player plays a land" is caused by the playing. One test in a game with no such card.
#[inline]
pub(super) fn note_entering<L: Layout>(
    t: &GameTable,
    of: &mut AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    e: &MatchedEvent<L>,
) {
    if t.can(Capability::AbilityTriggers)
        && matches!(e, MatchedEvent::Enters { .. })
        && trigger.event != TriggerEvent::PlaysLand
    {
        of.controller.note_entering();
    }
}

/// Whether `e` is the entry of a permanent that causes no ability to trigger ([`is_silent`]),
/// which `trigger` would trigger on. A land played enters too, but "whenever a player plays a
/// land" is caused by the playing.
#[inline]
pub(super) fn entering_is_silent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: &AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
) -> bool {
    matches!(*e, MatchedEvent::Enters { object, .. }
        if trigger.event != TriggerEvent::PlaysLand
            && (is_silent(s, t, object.slot) || is_silent_to(s, t, object.slot, of.source)))
}

/// A departure can cause a trigger by dying only if it goes to a graveyard (see [CR 700.4]):
/// "The term dies means 'is put into a graveyard from the battlefield.'" For a trigger that
/// looks back, both the dying permanent and the rule are read before the move (see CR 603.10a).
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
#[inline]
pub(crate) fn death_is_silent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    to: Zone,
) -> bool {
    to == Zone::Graveyard
        && !t.rules_of(RuleKind::DyingCausesNoTriggers).is_empty()
        && silences_death(s, t, Caused::dying(slot))
}

/// "From anywhere" checks the rule after the move (see [CR 603.10]): "Normally, objects
/// that exist immediately after an event are checked to see if the event matched any trigger
/// conditions". The permanent that died is still judged by what it was. An ability of the
/// graveyard card itself that triggers only on its own arrival sees the new card (see CR 400.7).
///
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
#[inline]
pub(super) fn arrival_is_silent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    trigger: &Trigger,
) -> bool {
    from == Zone::Battlefield
        && !t.rules_of(RuleKind::DyingCausesNoTriggers).is_empty()
        && !(matches!(trigger.subject, Subject::This)
            && matches!(
                trigger.event,
                TriggerEvent::PutIntoGraveyard { from: None }
                    | TriggerEvent::PutIntoGraveyardFrom(vellum_card::ZoneSet::ALL)
            ))
        && silences_death(s, t, Caused::arrived(slot, from))
}

#[cold]
#[inline(never)]
fn silences_death<L: Layout>(s: &State<L>, t: &GameTable, cause: Caused<L>) -> bool {
    makers(s, t, RuleKind::DyingCausesNoTriggers).any(|(maker, id, you)| {
        let Governed::DyingCausesNoTriggers(filter) = &t.rule(id).what else {
            unreachable!("a rule change that silences deaths");
        };
        cause.moves_a(s, t, filter, maker, you)
    })
}

/// Whether some permanent says that the permanent in `slot`, which has just entered, causes no
/// ability to trigger by entering ([`Governed::EnteringCausesNoTriggers`]). Both are read as they
/// are now, with everything that entered at once on the battlefield (see [CR 603.6a]): "Each time
/// an event puts one or more permanents onto the battlefield, all permanents on the battlefield
/// (including the newcomers) are checked for any enters-the-battlefield triggers that match the
/// event." One test in a game with no such card.
///
/// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
#[inline]
pub(super) fn is_silent<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::EnteringCausesNoTriggers).is_empty() && said_to_be_silent(s, t, slot)
}

#[cold]
#[inline(never)]
fn said_to_be_silent<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    makers(s, t, RuleKind::EnteringCausesNoTriggers).any(|(maker, id, you)| {
        let Governed::EnteringCausesNoTriggers(filter) = t.rule(id).what else {
            unreachable!("a rule change of the kind that silences entries");
        };
        filter.matches(s, t, slot, you, &s.words_of(maker))
    })
}

/// Whether the permanent in `slot`, which has just entered, causes a waiting delayed ability of
/// `source` not to trigger by entering ([`is_silent`], [`is_silent_to`]).
pub(crate) fn entry_is_silent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: Option<ObjectRef<L>>,
) -> bool {
    is_silent(s, t, slot) || is_silent_to(s, t, slot, source)
}

/// Whether some permanent says that the permanent in `slot`, which has just entered, causes no
/// ability of the permanent `source` to trigger ([`Governed::EnteringCausesNoTriggersOf`]). Each is
/// read as it is now, as [`is_silent`] reads them. An ability of anything but a permanent on the
/// battlefield, such as an emblem or a waiting delayed ability, still triggers. One test in a game
/// with no such card.
#[inline]
pub(super) fn is_silent_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: Option<ObjectRef<L>>,
) -> bool {
    !t.rules_of(RuleKind::EnteringCausesNoTriggersOf).is_empty()
        && source.is_some_and(|source| said_to_be_silent_to(s, t, slot, source))
}

#[cold]
#[inline(never)]
fn said_to_be_silent_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: ObjectRef<L>,
) -> bool {
    if !s.is_current(source) || s.object(source.slot).zone() != Zone::Battlefield {
        return false;
    }
    makers(s, t, RuleKind::EnteringCausesNoTriggersOf).any(|(maker, id, you)| {
        let Governed::EnteringCausesNoTriggersOf { entering, sources } = t.rule(id).what else {
            unreachable!("a rule change of the kind that silences entries for some permanents");
        };
        let words = s.words_of(maker);
        entering.matches(s, t, slot, you, &words) && sources.matches(s, t, source.slot, you, &words)
    })
}

/// How many additional times the ability `of` triggers, of the permanent or emblem it is on
/// ([CR 603.2d]): "An ability may state that a triggered ability triggers additional times. In
/// this case, rather than simply determining that such an ability has triggered, determine how
/// many times it should trigger, then that ability triggers that many times." Each static
/// ability that says so adds one. Its filter is read of the source, which is still where it was
/// as an ability that looks back in time is matched, so permanents that leave together count
/// each other. One test in a game with no such card. `caused` says what made it trigger, which
/// some of them ask ([`TriggerCause`]).
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
#[inline]
pub(super) fn additional<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    caused: impl FnOnce() -> Caused<L>,
) -> u64 {
    if t.rules_of(RuleKind::TriggersAgain).is_empty() {
        return 0;
    }
    said_to_trigger_again(s, t, of, caused())
}

/// Queues `pending`, the ability of a room its controller moved their venture marker into, once
/// and as often again as effects have room abilities trigger
/// ([`TriggerSources::DungeonRoomsYouOwn`], see [CR 603.2d]). The venture may follow an instruction
/// of the same resolution that left the layer results stale, so they are brought up to date first.
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
pub(crate) fn queue_room<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    let again = if t.rules_of(RuleKind::TriggersAgain).is_empty() {
        0
    } else {
        crate::continuous::layers::rederive(s, t)?;
        said_to_trigger_again(s, t, &pending.of, Caused::Room)
    };
    for _ in 0..=again {
        super::queue(s, t, pending)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn said_to_trigger_again<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    caused: Caused<L>,
) -> u64 {
    // The source, a permanent, a spell or an emblem in the command zone: an ability of a card in
    // another zone, such as a cycled one, is of none of these.
    let (source, is_spell) = match of.source {
        Some(source) if !s.is_current(source) => return 0,
        Some(source) => match s.object(source.slot).zone() {
            Zone::Battlefield => (Some(source.slot), false),
            Zone::Stack => (Some(source.slot), true),
            // An emblem's object sits in the command zone, and is matched as an emblem below
            // rather than as a permanent on the battlefield.
            Zone::Command if s.is_emblem(source.slot) => (None, false),
            Zone::Library
            | Zone::Hand
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Command
            | Zone::Merged
            | Zone::Outside
            | Zone::Nowhere => return 0,
        },
        None => (None, false),
    };
    // With no source, only an emblem's ability is one a rule change can name. Reading the
    // makers would read the layer results, which are stale where a sourceless ability such as
    // speed's triggers in the middle of dealing damage.
    // A room's ability triggers with those results up to date ([`queue_room`]).
    if source.is_none()
        && !matches!(caused, Caused::Room)
        && !(s.player(of.controller.seat()).emblems()).contains(&of.card)
    {
        return 0;
    }
    let mut again = 0u64;
    for (maker, id, you) in makers(s, t, RuleKind::TriggersAgain) {
        let rule = t.rule(id);
        let Governed::TriggersAgain {
            sources,
            cause,
            spells,
            another,
        } = rule.what
        else {
            unreachable!("a rule change of the kind that has abilities trigger again");
        };
        // See CR 112.1: "A spell is a card on the stack."
        if is_spell && !spells {
            continue;
        }
        let of_these = match (sources, source) {
            (TriggerSources::Permanents(filter), Some(source)) => {
                // "Of the chosen type": the one that this permanent chose as it entered.
                let x = s.chosen_x(t, maker, &filter);
                of.controller.seat() == you
                    && filter.matches_x(s, t, source, you, &s.words_of(maker), x)
            }
            (TriggerSources::ThisOrAttached(filter), Some(source)) => {
                source == maker
                    || (s.object(source).attached_to() == Some(maker)
                        && filter.matches(s, t, source, you, &s.words_of(maker)))
            }
            (TriggerSources::ThisOrYourEmblem, Some(source)) => source == maker,
            // The owner of the dungeon controls its rooms' abilities (see CR 309.4c).
            (TriggerSources::DungeonRoomsYouOwn, _) => {
                matches!(caused, Caused::Room) && of.controller.seat() == you
            }
            // An ability with no source is an emblem's, or a designation's or a dungeon's.
            (TriggerSources::ThisOrYourEmblem, None) => {
                of.controller.seat() == you && s.player(you).emblems().contains(&of.card)
            }
            (TriggerSources::Permanents(_) | TriggerSources::ThisOrAttached(_), None) => false,
        };
        if of_these && caused.is(s, t, cause, maker, you) {
            // Two Equipment may each give the one creature this ability.
            let said = (s.abilities(t, maker))
                .filter(|(_, a)| a.rule().is_some_and(|named| std::ptr::eq(named, rule)))
                .count();
            let said = u64::try_from(said).unwrap_or(u64::MAX).max(1);
            // "Another permanent" leaves out the one that says it, and of a stack of tokens in
            // one slot each hears all the others.
            let makers = if another && source == Some(maker) {
                s.multiplicity(maker) - 1
            } else {
                s.multiplicity(maker)
            };
            again = again.saturating_add(makers.saturating_mul(said));
        }
    }
    again
}

/// Computes the trigger batch `(count, per_member)` for a trigger firing in a batch-capable
/// layout (`State<Large>`), scaling by source multiplicity `Ms` and event multiplicity `Me`
/// (see CR 603.2c). Returns `None` when the resulting count is zero.
#[allow(clippy::too_many_lines)] // One exhaustive match, an arm per event.
pub(super) fn batch<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    source: Option<ObjectRef<L>>,
    e: &MatchedEvent<L>,
) -> Option<L::Batch> {
    let base = u64::from(times(s, t, trigger, e));
    if base == 0 {
        return None;
    }
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    let members = |object| members(s, object);
    let total = match *e {
        MatchedEvent::Enters {
            object,
            multiplicity,
            ..
        }
        | MatchedEvent::Discard {
            object,
            multiplicity,
        }
        | MatchedEvent::PutIntoGraveyard {
            object,
            multiplicity,
            ..
        }
        | MatchedEvent::LeavesGraveyard {
            object,
            multiplicity,
        } => pair_count(source, object, &trigger.subject, ms, multiplicity.get())
            .saturating_mul(base),
        // "Whenever a source you control deals noncombat damage to a creature": each token of a
        // stack dealt it is a creature of its own, and noncombat damage is one source's however
        // many tokens its stack holds.
        MatchedEvent::Damage {
            to: Recipient::Permanent(object),
            ..
        } if matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
            && matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    dealing: Dealing::Noncombat,
                    ..
                } | TriggerEvent::DealsDamage {
                    to: vellum_card::DealtTo::SoleTarget(_),
                    ..
                }
            ) =>
        {
            ms.saturating_mul(members(object)).saturating_mul(base)
        }
        // "Whenever a creature you control deals combat damage to a planeswalker": each token of a
        // stack is a source of its own. A stack of blockers or attackers fights one to one, so
        // the larger stack holds the pairs.
        MatchedEvent::Damage {
            source: dmg_source,
            to: Recipient::Permanent(object),
            combat: true,
            ..
        } if matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
            && matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    to: vellum_card::DealtTo::Permanent(_),
                    ..
                }
            ) =>
        {
            let pairs = members(dmg_source).max(members(object));
            pair_count(source, dmg_source, &trigger.subject, ms, pairs).saturating_mul(base)
        }
        MatchedEvent::Damage {
            source: dmg_source, ..
        }
        | MatchedEvent::DealtTotal {
            source: dmg_source, ..
        } => pair_count(
            source,
            dmg_source,
            &trigger.subject,
            ms,
            members(dmg_source),
        )
        .saturating_mul(base),
        // The object the trigger is about: the permanent dealt damage, or for a player dealt
        // damage, the source that dealt it. "Whenever you're dealt damage" counts the player
        // once for all the damage dealt at once, however many tokens a stack of sources holds.
        MatchedEvent::DealtDamage {
            source: dmg_source,
            to,
            combat,
            ..
        } => {
            if let TriggerEvent::IsDealtDamage { to: taker, .. } = trigger.event
                && taker.names_the_sources_controller()
                && let Recipient::Permanent(object) = to
            {
                // Each token of a stack is a permanent of its own, and in combat a source of its
                // own too. Attackers and blockers that both stand for several tokens fight one to
                // one, so the larger stack holds the pairs.
                let sources = if combat { members(dmg_source) } else { 1 };
                let pairs = sources.max(members(object));
                let watchers = if matches!(trigger.subject, Subject::This) {
                    1
                } else {
                    ms
                };
                return L::Batch::of(watchers.saturating_mul(pairs).saturating_mul(base), ms > 1);
            }
            let object = match to {
                Recipient::Permanent(object) => object,
                Recipient::Player(_) => dmg_source,
            };
            let per_player = matches!(
                trigger.event,
                TriggerEvent::IsDealtDamage {
                    to: DamageTaker::Player,
                    ..
                }
            );
            let me = if per_player { 1 } else { members(object) };
            pair_count(source, object, &trigger.subject, ms, me).saturating_mul(base)
        }
        MatchedEvent::Block { blocker } => {
            pair_count(source, blocker, &trigger.subject, ms, members(blocker)).saturating_mul(base)
        }
        // Each token of a stack that changed control, phased in, transformed or was given counters
        // is a permanent of its own.
        MatchedEvent::ControlChanged { object, .. }
        | MatchedEvent::PhasesIn { object }
        | MatchedEvent::Transformed { object }
        | MatchedEvent::CountersPut { object, .. } => {
            pair_count(source, object, &trigger.subject, ms, members(object)).saturating_mul(base)
        }
        // Each token of a stack that turned is a permanent of its own, unless the trigger says
        // "one or more".
        MatchedEvent::Tapped { object, .. } | MatchedEvent::Untapped { object }
            if !trigger.batched =>
        {
            pair_count(source, object, &trigger.subject, ms, members(object)).saturating_mul(base)
        }
        // Each token of a stack that entered attached is an attachment of its own.
        MatchedEvent::BecomesAttached { attachment, .. } => pair_count(
            source,
            attachment,
            &trigger.subject,
            ms,
            members(attachment),
        )
        .saturating_mul(base),
        // One attacker of a declaration, matched against "whenever a creature you control
        // attacks" (`attack::fire_each`).
        MatchedEvent::Attack { attackers, .. }
            if super::attack::each_attacker(trigger)
                && let Some(attacker) = attackers.sole() =>
        {
            let object = s.object_ref(attacker);
            pair_count(source, object, &trigger.subject, ms, members(object)).saturating_mul(base)
        }
        MatchedEvent::Attack { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::Draw { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::DoorUnlocked { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::BecomesPlotted { .. }
        | MatchedEvent::FinalSagaChapter { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::Unblocked { .. }
        | MatchedEvent::CountersRemoved { .. }
        | MatchedEvent::Tapped { .. }
        | MatchedEvent::Untapped { .. }
        | MatchedEvent::TappedTogether { .. }
        | MatchedEvent::ExcessDamage { .. }
        | MatchedEvent::UntappedInStep { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::LifeLostExactly { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::CountersPutOnPlayer { .. }
        | MatchedEvent::CountersGotten { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::DieRolled { .. }
        | MatchedEvent::FlipWon { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. }
        | MatchedEvent::ManaAbilityResolved { .. } => ms.saturating_mul(base),
        // Counted in full, which `times` would cut at 255: one trigger for each event, in one
        // batch however many copies a storm or "copy it N times" made.
        MatchedEvent::LifeGained { events: n, .. } | MatchedEvent::Copied { copies: n, .. } => {
            ms.saturating_mul(n.into())
        }
    };
    L::Batch::of(total, ms > 1)
}

/// Cuts `batch`, the batch of an ability that triggers only so many times each turn, to one
/// occurrence for each member of its source's stack: an event with several occurrences (three
/// counters put at once) triggers each permanent's ability once.
pub(super) fn once_each_turn<L: Layout>(
    s: &State<L>,
    source: Option<ObjectRef<L>>,
    batch: L::Batch,
) -> L::Batch {
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    if batch.count() <= ms {
        return batch;
    }
    L::Batch::of(ms, batch.per_member()).unwrap_or(batch)
}

/// Computes the trigger batch `(count, per_member)` for a leaves-the-battlefield look-back
/// trigger in a batch-capable layout (see CR 603.10a).
pub(super) fn look_back_batch<L: Layout>(
    s: &State<L>,
    subject: &Subject,
    source: Option<ObjectRef<L>>,
    left: ObjectRef<L>,
) -> Option<L::Batch> {
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    let me = if s.is_current(left) {
        s.multiplicity(left.slot)
    } else {
        1
    };
    let total = pair_count(source, left, subject, ms, me);
    L::Batch::of(total, ms > 1)
}

/// Total trigger instances when `ms` identical source permanents observe `me` identical event
/// objects: self-triggers (`Subject::This`) fire once per member (`ms`), self-observing
/// "another" triggers fire `ms * (ms - 1)`, and distinct-slot pairs fire `ms * me`.
#[inline]
pub(super) fn pair_count<L: Layout>(
    source: Option<ObjectRef<L>>,
    event_object: ObjectRef<L>,
    subject: &Subject,
    ms: u64,
    me: u64,
) -> u64 {
    if source.is_some_and(|src| src.slot == event_object.slot) {
        match subject {
            Subject::This => ms,
            Subject::Carried(_) => 0,
            Subject::Another(_) => ms.saturating_mul(ms.saturating_sub(1)),
            // Each member is "this" to itself and "another" to the rest.
            Subject::A(_)
            | Subject::ThisOr(_)
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers => ms.saturating_mul(me),
        }
    } else {
        ms.saturating_mul(me)
    }
}
