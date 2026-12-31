//! Matches the events of blocking pairs ("becomes blocked", "blocks or becomes blocked", which
//! may be "by one or more creatures" that the ability then carries together), of
//! attackers no blocker was declared for ("attacks and isn't blocked"), and of counters removed
//! ("when the last time counter is removed", "whenever one or more loyalty counters are removed").
//!
//! Implements: CR 509.3b, CR 509.3c, CR 509.3d, CR 509.3e, CR 509.3g

use vellum_card::{CounterKind, Filter, Players, Stat, Trigger, Words};
use vellum_kernel::Number as _;
use vellum_kernel::event::BlockMade;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::listener::{BlockedTrigger, ClassifiedTrigger};

use super::attack::{attacks_one_of, names_carried};
use super::subject::MatchSubject;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;

/// One blocking pair, as an event a trigger may match.
#[derive(Clone, Copy)]
pub(super) struct Pair<L: Layout> {
    pub(super) attacker: ObjectRef<L>,
    pub(super) blocker: ObjectRef<L>,
    pub(super) first_for_attacker: bool,
    pub(super) first_for_blocker: bool,
    pub(super) block: BlockMade<L>,
}

/// What a blocking trigger of the subject's source triggers with on one pair, if it does: the
/// opposing creature with its controller as the player, or for "becomes blocked" with no filter the
/// attacker with the player it attacks.
///
/// A "becomes blocked" ability ([CR 509.3c]) "generally triggers only once each combat for that
/// creature, even if it's blocked by multiple creatures", so it reads only the attacker's first
/// pair. A "becomes blocked by a creature" ability ([CR 509.3d]) "triggers once for each
/// creature that blocks the specified creature", so a filter reads every pair. The "blocks"
/// half and a "blocks a [filter] creature" ability follow [CR 509.3b]: a "blocks a creature"
/// ability "triggers once for each attacking creature the creature with the ability blocks." Both
/// "won't trigger if the creature is put onto the battlefield blocking", and "becomes blocked by a
/// creature" will.
///
/// [CR 509.3b]: https://yawgatog.com/resources/magic-rules/#R5093b
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
#[cold]
#[inline(never)]
pub(super) fn blocked<L: Layout>(
    subject: &MatchSubject<'_, L>,
    kind: BlockedTrigger,
    one_or_more: bool,
    pair: Pair<L>,
    words: impl Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    // "One or more creatures become blocked" are matched together (`super::together`).
    if one_or_more && matches!(kind, BlockedTrigger::BecomesBlocked { by: None }) {
        return None;
    }
    let s = subject.state;
    // An effect made it blocked, and no creature blocks it, so it names itself as its blocker:
    // nothing that asks which creature blocked it triggers.
    let alone = pair.blocker == pair.attacker;
    if alone
        && matches!(
            kind,
            BlockedTrigger::BecomesBlocked { by: Some(_) }
                | BlockedTrigger::BlocksOrBecomesBlocked { by: Some(_) }
        )
    {
        return None;
    }
    let (by, other, first) = match kind {
        BlockedTrigger::BecomesBlocked { by } => {
            if !subject.matches(pair.attacker, &words) {
                return None;
            }
            if by.is_none() {
                return pair
                    .first_for_attacker
                    .then(|| of_attacker(s, pair.attacker));
            }
            if let Some(filter) = by.filter(|_| one_or_more) {
                return first_of_the_blockers(subject, filter, pair, &words)
                    .then(|| of_attacker(s, pair.attacker));
            }
            (by, pair.blocker, false)
        }
        BlockedTrigger::Blocks { what } => {
            if !pair.block.blocks() || !subject.matches(pair.blocker, &words) {
                return None;
            }
            if one_or_more {
                return first_of_the_attackers(subject, what, pair, &words)
                    .then(|| TriggerInfo::new(None, subject.controller, L::Count::ZERO));
            }
            (Some(what), pair.attacker, false)
        }
        // Matched on an unblocked attacker's own event ([`unblocked`]), never on a pair.
        BlockedTrigger::Unblocked => return None,
        BlockedTrigger::BlocksOrBecomesBlocked { by } => {
            if let Some(filter) = by.filter(|_| one_or_more) {
                let blocks = pair.block.blocks() && subject.matches(pair.blocker, &words);
                let once = if blocks {
                    first_of_the_attackers(subject, filter, pair, &words)
                } else {
                    subject.matches(pair.attacker, &words)
                        && first_of_the_blockers(subject, filter, pair, &words)
                };
                return once.then(|| TriggerInfo::new(None, subject.controller, L::Count::ZERO));
            }
            if pair.block.blocks() && subject.matches(pair.blocker, &words) {
                (by, pair.attacker, pair.first_for_blocker)
            } else if subject.matches(pair.attacker, &words) {
                (by, pair.blocker, pair.first_for_attacker)
            } else {
                return None;
            }
        }
        BlockedTrigger::BecomesBlockedByAtLeast(n) => {
            return (subject.matches(pair.attacker, &words) && reaches(s, pair, n))
                .then(|| of_attacker(s, pair.attacker));
        }
        // The creatures on the other side are carried together ([`carry_opposing`]).
        BlockedTrigger::BlocksOrBecomesBlockedOnce => {
            let blocks = pair.first_for_blocker && subject.matches(pair.blocker, &words);
            let blocked = pair.first_for_attacker && subject.matches(pair.attacker, &words);
            return (blocks || blocked)
                .then(|| TriggerInfo::new(None, subject.controller, L::Count::ZERO));
        }
    };
    let passes = match by {
        None => first,
        Some(filter) => {
            // The creature the event names first is the other one of the pair.
            let own = if other == pair.attacker {
                pair.blocker
            } else {
                pair.attacker
            };
            opposing_passes(subject, filter, own, other, &words)
        }
    };
    passes.then(|| TriggerInfo::new(Some(other), s.controller(other.slot), L::Count::ZERO))
}

/// Whether `pair` is the one that makes its attacker blocked by `n` or more creatures ([CR 509.3e]):
/// "the ability triggers if the creature blocks or is blocked by that many creatures when blockers
/// are declared. Effects that add or remove blockers can also cause such abilities to trigger." The
/// whole declaration is made before the first pair is matched, so a declared pair is that one if it
/// is the attacker's first and has enough beside it. A creature put onto the battlefield blocking is
/// that one only if there were too few blockers without it.
///
/// [CR 509.3e]: https://yawgatog.com/resources/magic-rules/#R5093e
#[cold]
#[inline(never)]
fn reaches<L: Layout>(s: &State<L>, pair: Pair<L>, n: u8) -> bool {
    let mut blockers = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.object(slot).blocks(pair.attacker.slot) {
            blockers.insert(slot);
        }
    }
    let enough = |blockers| s.each_token(blockers).count() >= u64::from(n);
    if !enough(blockers) {
        return false;
    }
    if pair.block == BlockMade::Declared {
        return pair.first_for_attacker;
    }
    blockers.remove(pair.blocker.slot);
    if let BlockMade::Again { beside } = pair.block {
        // Both were removed from combat first, and the first of them to block it triggers for both.
        if blockers.contains(beside) && comes_before(s, beside, pair.blocker.slot) {
            return false;
        }
        blockers.remove(beside);
    }
    !enough(blockers)
}

/// Whether the permanent in `one` comes before the one in `other` in battlefield order.
fn comes_before<L: Layout>(s: &State<L>, one: L::Slot, other: L::Slot) -> bool {
    (s.battlefield().iter()).find(|&&slot| slot == one || slot == other) == Some(&one)
}

/// Whether `pair` is the one on which "becomes blocked by one or more [filter] creatures"
/// triggers, once for all of them ([CR 603.2c]): "An ability triggers only once each time its
/// trigger event occurs." The whole declaration is made before the first pair is matched, so a
/// declared pair is that one if it is the attacker's first and any of its blockers passes. A
/// creature put onto the battlefield blocking triggers it only if no other blocker passes, and so does
/// one that an effect has block again.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
fn first_of_the_blockers<L: Layout>(
    subject: &MatchSubject<'_, L>,
    filter: &Filter,
    pair: Pair<L>,
    words: &dyn Fn() -> Words,
) -> bool {
    let s = subject.state;
    let compared = compared_power(subject, filter, pair.attacker);
    let passes = |slot| {
        s.object(slot).blocks(pair.attacker.slot)
            && filter.matches_wide(
                s,
                subject.table,
                slot,
                subject.controller,
                &words(),
                compared,
            )
    };
    let mut blockers = s.battlefield().iter().copied();
    if pair.block == BlockMade::Declared {
        pair.first_for_attacker && blockers.any(passes)
    } else {
        // Of two that block again, both were removed from combat first, and the first that passes
        // triggers for both.
        let left_too = |slot| {
            matches!(pair.block, BlockMade::Again { beside }
                if slot == beside && !comes_before(s, beside, pair.blocker.slot))
        };
        passes(pair.blocker.slot)
            && !blockers.any(|slot| slot != pair.blocker.slot && !left_too(slot) && passes(slot))
    }
}

/// [`first_of_the_blockers`] for the other side: whether `pair` is the one on which "blocks one or
/// more [filter] creatures" triggers, once for all the attackers its blocker blocks
/// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
fn first_of_the_attackers<L: Layout>(
    subject: &MatchSubject<'_, L>,
    filter: &Filter,
    pair: Pair<L>,
    words: &dyn Fn() -> Words,
) -> bool {
    let s = subject.state;
    let compared = compared_power(subject, filter, pair.blocker);
    let passes = |slot| {
        s.object(pair.blocker.slot).blocks(slot)
            && filter.matches_wide(
                s,
                subject.table,
                slot,
                subject.controller,
                &words(),
                compared,
            )
    };
    let mut attackers = s.battlefield().iter().copied();
    if pair.block == BlockMade::Declared {
        pair.first_for_blocker && attackers.any(passes)
    } else {
        passes(pair.attacker.slot)
            && !attackers.any(|slot| slot != pair.attacker.slot && passes(slot))
    }
}

/// Has `pending`, a "whenever [subject] blocks or becomes blocked by one or more creatures" ability
/// that triggered on the pair `e`, carry every creature on the other side of that block if its
/// effect names them: "you may exile one of those creatures" ([`Objects::Carried`]). The whole
/// declaration is made before the first pair is matched, so all of them are there. They stay those
/// creatures if they leave combat, and one that has left the battlefield is not found (see
/// CR 400.7).
///
/// [`Objects::Carried`]: vellum_card::Objects::Carried
#[cold]
#[inline(never)]
pub(super) fn carry_opposing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    let &MatchedEvent::Blocked {
        attacker, blocker, ..
    } = e
    else {
        return Ok(());
    };
    let of = &pending.of;
    if !names_carried(super::ability(t, of)) {
        return Ok(());
    }
    let source = of.source.map(|source| source.slot);
    let words = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source,
        controller: of.controller.seat(),
    };
    let blocking = subject.matches(blocker, || words);
    let mut opposing = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        let opposes = if blocking {
            s.object(blocker.slot).blocks(slot)
        } else {
            s.object(slot).blocks(attacker.slot)
        };
        if opposes {
            opposing.insert(slot);
        }
    }
    pending.info = s.carry(pending.info, opposing)?;
    Ok(())
}

/// Has `pending`, a "whenever [subject] blocks or becomes blocked by a creature" ability that
/// triggered on the pair `e`, carry the creature that it is about beside the one on the other side,
/// if its effect names it: "destroy both creatures" ([`Objects::Carried`]). It stays that creature
/// if the Equipment with the ability moves to another (see [CR 608.2k]): "it still affects that object
/// even if the object has changed characteristics."
///
/// [CR 608.2k]: https://yawgatog.com/resources/magic-rules/#R6082k
/// [`Objects::Carried`]: vellum_card::Objects::Carried
#[cold]
#[inline(never)]
pub(super) fn carry_subject<L: Layout>(
    s: &mut State<L>,
    ability: &vellum_card::Ability,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::Blocked {
        attacker, blocker, ..
    } = e
        && names_carried(ability)
    {
        let subject = if pending.info.object == Some(attacker) {
            blocker
        } else {
            attacker
        };
        pending.info = s.carry_beside(pending.info, subject)?;
    }
    Ok(())
}

/// What "whenever [subject] attacks and isn't blocked" triggers with on an attacking creature
/// no blocker was declared for ([CR 509.3g]): such an ability "triggers if no creatures are
/// declared as blockers for that creature. It will trigger even if the creature was never
/// declared as an attacker (for example, if it entered the battlefield attacking)." The
/// attacker is its object and the player it attacks the player. An ability that names the players
/// attacked, "attacks a player and isn't blocked", never triggers on an attack on a planeswalker or
/// a battle.
///
/// A batched one, "one or more creatures attack you and aren't blocked", triggers once for the whole
/// declaration ([CR 603.2c]: "An ability triggers only once each time its trigger event occurs."),
/// on the first of those creatures in battlefield order. It names none of them, and the player who
/// controls them is its player. The whole declaration is made before the first creature is matched.
///
/// [CR 509.3g]: https://yawgatog.com/resources/magic-rules/#R5093g
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn unblocked<L: Layout>(
    subject: &MatchSubject<'_, L>,
    kind: BlockedTrigger,
    trigger: &Trigger,
    attacker: ObjectRef<L>,
    words: impl Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    let s = subject.state;
    let accepts = |attacker: ObjectRef<L>| {
        (trigger.whose == Players::EachPlayer
            || attacks_one_of(s, attacker.slot, &trigger.whose, subject.controller))
            && subject.matches(attacker, &words)
    };
    if !matches!(kind, BlockedTrigger::Unblocked) || !accepts(attacker) {
        return None;
    }
    if !trigger.batched {
        return Some(of_attacker(s, attacker));
    }
    let first = (s.battlefield().iter().copied())
        .take_while(|&slot| slot != attacker.slot)
        .all(|slot| !s.is_unblocked(slot) || !accepts(s.object_ref(slot)));
    first.then(|| TriggerInfo::new(None, s.controller(attacker.slot), L::Count::ZERO))
}

/// What a trigger about `attacker` alone carries: that creature, and the player it attacks. See
/// CR 508.5: "If an ability of an attacking creature refers to a defending player, ... the
/// defending player it's referring to is the player that creature is attacking, the controller of
/// the planeswalker that creature is attacking, or the protector of the battle that creature is
/// attacking."
fn of_attacker<L: Layout>(s: &State<L>, attacker: ObjectRef<L>) -> TriggerInfo<L> {
    let defending =
        (s.defending_player(attacker.slot)).unwrap_or_else(|| s.controller(attacker.slot));
    TriggerInfo::new(Some(attacker), defending, L::Count::ZERO)
}

/// The number the opposing creature's filter of a blocking trigger is passed: where it compares
/// with [`vellum_card::StatValue::TriggeringPower`], the power of `own`, the creature the event
/// names first, as the event happens. A negative power is passed as two's complement, which the
/// filter reads back (see [CR 107.1b]): "If a calculation or comparison needs to use a negative
/// value, it does so." Otherwise zero.
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
fn compared_power<L: Layout>(
    subject: &MatchSubject<'_, L>,
    filter: &Filter,
    own: ObjectRef<L>,
) -> u64 {
    if filter.reads_triggering_power() {
        (subject
            .state
            .filter_stat(subject.table, own.slot, Stat::Power))
        .cast_unsigned()
    } else {
        0
    }
}

/// Whether the opposing creature of a pair passes the trigger's filter, read for the ability's
/// controller, beside `own`, the creature the event names first.
fn opposing_passes<L: Layout>(
    subject: &MatchSubject<'_, L>,
    filter: &Filter,
    own: ObjectRef<L>,
    other: ObjectRef<L>,
    words: impl Fn() -> Words,
) -> bool {
    subject.state.is_current(other)
        && filter.matches_wide(
            subject.state,
            subject.table,
            other.slot,
            subject.controller,
            &words(),
            compared_power(subject, filter, own),
        )
}

/// What "when the last [kind] counter is removed from [subject]" and "whenever one or more [kind]
/// counters are removed from [subject]" trigger with on a removal of `removed` counters, of a kind
/// and in a number, from `object`. The first asks that none of that kind is left on it now, after
/// the removal. The object, the ability's controller and, of the second, how many were removed.
#[cold]
#[inline(never)]
pub(super) fn counters_removed<L: Layout>(
    subject: &MatchSubject<'_, L>,
    classified: &ClassifiedTrigger,
    object: ObjectRef<L>,
    removed: (CounterKind, L::Count),
    words: impl Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    let (kind, number) = removed;
    let (wanted, amount) = if let ClassifiedTrigger::CountersRemoved(wanted) = *classified {
        (wanted, number)
    } else if let ClassifiedTrigger::LastCounterRemoved(wanted) = *classified
        && subject.state.counters_of(object.slot, kind).is_zero()
    {
        (wanted, L::Count::ZERO)
    } else {
        return None;
    };
    (wanted == kind && subject.matches(object, words))
        .then(|| TriggerInfo::new(Some(object), subject.controller, amount))
}

/// Whether the block of `blocker` is one the subject's "blocks" ability triggers on. A batched one,
/// "whenever one or more creatures block", triggers once for the whole declaration (see CR 603.2c):
/// on the first blocker in battlefield order that the subject accepts.
pub(super) fn declares<L: Layout>(
    subject: &MatchSubject<'_, L>,
    batched: bool,
    (blocker, block): (ObjectRef<L>, BlockMade<L>),
    words: &dyn Fn() -> Words,
) -> bool {
    let s = subject.state;
    let accepts = |slot| s.object(slot).is_blocking() && subject.matches(s.object_ref(slot), words);
    subject.matches(blocker, words)
        && (!batched
            || (s.battlefield().iter().copied())
                .take_while(|&slot| slot != blocker.slot)
                // Of two that an effect has block again, only those two block now.
                .filter(|&slot| !matches!(block, BlockMade::Again { beside } if beside != slot))
                .all(|slot| !accepts(slot)))
}
