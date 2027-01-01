//! Paying a cost that removes counters from among permanents its player controls: of one kind
//! ([`CostPart::remove_counters_among`]), as Iron Spider, Stark Upgrade's "Remove two +1/+1
//! counters from among artifacts you control", or of any kinds
//! ([`CostPart::remove_any_counters_among`]), as Quilled Greatwurm's "by removing six counters
//! from among creatures you control". Each pick of a permanent takes one counter from
//! it, and it is offered again while it has another, so one permanent may supply them all.
//! It is asked in the step that pays a part one choice at a time ([`CastStep::Objects`]), whose
//! `left` counts the counters still to remove. With one way to pay, nothing is asked. A permanent
//! picked for a counter of any kind that has two kinds or more is kept in that step's `chosen`
//! while its player is asked which kind leaves it.
//!
//! "Remove X counters from an artifact or creature you control"
//! ([`CostPart::remove_x_counters_from_one`]) is asked in the same step: one permanent is picked, and
//! it stays in `chosen` while its player is asked for the kind of each counter it gives.
//!
//! Implements: none. Pays a part as the enclosing module does (see CR 601.2h).

use super::{
    Bitboard, CastStep, Casting, CostAction, CostPart, CounterKind, Decision, Full, GameTable,
    Layout, Opt, Paid, PayingObjects, Pending, Sink, State, candidates_through, itself, part_paid,
    step, top,
};
use crate::card::Words;
use crate::game::Game;
use crate::layout::Queue as _;
use crate::zones::counters::{self, any};

/// The counters a part takes from the permanents chosen for it.
#[derive(Clone, Copy)]
pub(super) struct Taken {
    /// Their kind, or `None` for counters of any kind.
    pub(super) kind: Option<CounterKind>,
    /// Whether one permanent gives them all ([`CostAction::RemoveCountersFromOne`]).
    pub(super) from_one: bool,
}

/// The counters `action` takes from the permanents chosen for it, if it takes any.
pub(super) fn removes(action: CostAction) -> Option<Taken> {
    if let CostAction::RemoveCounter(kind) = action {
        Some(Taken {
            kind,
            from_one: false,
        })
    } else if action == CostAction::RemoveCountersFromOne {
        Some(Taken {
            kind: None,
            from_one: true,
        })
    } else {
        None
    }
}

/// How many counters of `kind`, or of every kind with none, the permanents `among` have together ([CR 118.3]): "A player
/// can't pay a cost without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(super) fn total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    among: Bitboard<L::Slot>,
    kind: Option<CounterKind>,
) -> u64 {
    s.each_token(among)
        .sum(|slot| any::removable(s, t, slot, kind))
}

/// The largest X that `able`, the permanents or cards that could pay it, allow for a part that
/// does `action` to exactly X of them ([`vellum_card::Measure::ExactlyX`]): the number of them, or
/// of the counters on them together where the part removes X counters from among them, or of those on
/// the one that has the most where one permanent gives them all ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully." A payment counts the counters left to remove in a `u8`, so no larger X is offered.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn most_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    action: CostAction,
) -> u64 {
    match removes(action) {
        Some(Taken {
            kind,
            from_one: true,
        }) => {
            let most = able
                .one_per_stack()
                .sorted(|slot| slot)
                .into_iter()
                .map(|slot| any::removable(s, t, slot, kind));
            most.max().unwrap_or(0).min(u64::from(u8::MAX))
        }
        Some(Taken { kind, .. }) => total(s, t, able, kind).min(u64::from(u8::MAX)),
        None => s.each_token(able).count(),
    }
}

/// Pays what is left of the part at `index`, `left` counters, or asks for the permanent the
/// next one comes from. Returns whether it asked.
///
/// Where one permanent alone has counters to take and they are of one kind, or all the
/// permanents together have no more than are left, there is one way to pay and every counter
/// goes at once.
pub(super) fn pay_or_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    index: u8,
    mut left: u8,
) -> Result<bool, Full> {
    let entry = top(s);
    let Some(Paid::Part(CostPart::Chosen(action, chosen))) = part_paid(s, t, entry, &c, index)
    else {
        unreachable!("a part paid with counters");
    };
    let Some(Taken { kind, from_one }) = removes(*action) else {
        unreachable!("a part paid with counters");
    };
    let words: Words = s.entry_words(entry);
    let among = candidates_through(s, t, c.player, itself(entry), *action, chosen, words);
    if from_one {
        let able = giving(s, t, among, left);
        return match able.one_per_stack().sole() {
            _ if left == 0 => announce(s, t, sink, c.player),
            Some(slot) => take_from_one(s, t, sink, c, index, slot, left),
            None => {
                c.step = CastStep::Objects(PayingObjects::start(index, left));
                s.ask(Pending::Casting(c));
                Ok(true)
            }
        };
    }
    let one_payment = total(s, t, among, kind) <= u64::from(left)
        || (among.one_per_stack().count() < 2
            && among.all(|slot| any::only_kind(s, slot, kind).is_some()));
    // For an alternate payment, even a sole candidate identifies the payment in a
    // replay. A one-answer decision is silent in play (see CR 601.2h).
    if left > 0 && (!one_payment || c.cost_choice().is_some()) {
        c.step = CastStep::Objects(PayingObjects::start(index, left));
        s.ask(Pending::Casting(c));
        return Ok(true);
    }
    for slot in s.in_game_order(t, among)?.iter().copied() {
        while left > 0 && any::removable(s, t, slot, kind) > 0 {
            // One of a stack of identical tokens has its own share of the counters.
            let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            for &each in CounterKind::ALL {
                let has = any::removable(s, t, one, Some(each));
                if has > 0 && kind.is_none_or(|kind| kind == each) {
                    let n = u8::try_from(has).map_or(left, |has| has.min(left));
                    take(s, t, sink, (one, c.player), each, n)?;
                    left -= n;
                }
            }
            if one == slot {
                break;
            }
        }
    }
    announce(s, t, sink, c.player)
}

/// Those of `able` that have at least `n` counters, any one of which can give them all.
pub(super) fn giving<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    n: u8,
) -> Bitboard<L::Slot> {
    able.filter(|slot| any::removable(s, t, slot, None) >= u64::from(n))
}

/// Takes the last `left` counters of the part at `index` from the permanent in `slot`, which was
/// chosen to give them all, or asks which kind the next one is. Returns whether it asked: not where
/// its counters are of one kind or none stays there, since the counters then go at once.
fn take_from_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    index: u8,
    slot: L::Slot,
    mut left: u8,
) -> Result<bool, Full> {
    let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    if left > 0
        && any::removable(s, t, one, None) > u64::from(left)
        && any::only_kind(s, one, None).is_none()
    {
        let mut paying = PayingObjects::start(index, left);
        paying.chosen = Bitboard::single(one);
        c.step = CastStep::Objects(paying);
        s.ask(Pending::Casting(c));
        return Ok(true);
    }
    for &kind in CounterKind::ALL {
        let has = any::removable(s, t, one, Some(kind));
        let n = u8::try_from(has).map_or(left, |has| has.min(left));
        if n > 0 {
            take(s, t, sink, (one, c.player), kind, n)?;
            left -= n;
        }
    }
    announce(s, t, sink, c.player)
}

/// Has abilities hear of what a paid part took, one removal from each permanent. Returns that
/// nothing is left to ask.
fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: crate::ids::Seat,
) -> Result<bool, Full> {
    counters::among::announce(&mut Game::new(s, t, sink), player)?;
    Ok(false)
}

/// Takes `n` counters of `kind` from the permanent in `slot`. Abilities hear of them with the
/// rest the part takes from it, once the part is paid ([`announce`]).
fn take<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, player): (L::Slot, crate::ids::Seat),
    kind: CounterKind,
    n: u8,
) -> Result<(), Full> {
    let object = s.object_ref(slot);
    counters::among::hold(&mut Game::new(s, t, sink), object, kind, n.into(), player)
}

/// The question of which kind of counter leaves the permanent just picked, where the casting `c`
/// paying a part that does `action` waits for that answer ([`any::question`]).
#[cold]
#[inline(never)]
pub(super) fn kind_question<L: Layout>(
    s: &State<L>,
    c: &Casting<L>,
    action: CostAction,
) -> Result<Option<Decision<L>>, Full> {
    match (removes(action), step(c).chosen.one_per_stack().sole()) {
        (Some(Taken { kind, .. }), Some(slot)) => any::question(s, c.player, slot, kind, false),
        _ => Ok(None),
    }
}

/// Applies an answer, a permanent picked or the kind of counter that leaves the one picked: one
/// counter leaves that permanent, and the rest of the part is paid or asked for. A permanent with
/// a choice of kinds asks for the kind first.
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    Taken { kind, from_one }: Taken,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let mut paying = step(&c);
    if from_one {
        let (slot, left) = if let Some(picked) = paying.chosen.one_per_stack().sole() {
            let kind = any::answered(option).expect("a cost's removal has no Done");
            take(s, t, sink, (picked, c.player), kind, 1)?;
            crate::continuous::layers::refresh(s, t, sink)?;
            (picked, paying.left - 1)
        } else {
            let slot = object.expect("a permanent to take counters from");
            (slot, paying.left)
        };
        if take_from_one(s, t, sink, c, paying.part, slot, left)? {
            return Ok(());
        }
        return super::pay(s, t, sink, c, paying.part + 1);
    }
    let (one, kind) = if let Some(picked) = paying.chosen.one_per_stack().sole() {
        let kind = any::answered(option).expect("a cost's removal has no Done");
        paying.chosen = Bitboard::EMPTY;
        (picked, kind)
    } else {
        let one = object.expect("a permanent to take a counter from");
        let Some(only) = any::only_kind(s, one, kind) else {
            paying.chosen = Bitboard::single(one);
            c.step = CastStep::Objects(paying);
            s.ask(Pending::Casting(c));
            return Ok(());
        };
        (one, only)
    };
    take(s, t, sink, (one, c.player), kind, 1)?;
    // The filter is read of the permanents as they are now, without the counter.
    crate::continuous::layers::refresh(s, t, sink)?;
    if pay_or_ask(s, t, sink, c, paying.part, paying.left - 1)? {
        return Ok(());
    }
    // The parts printed on the spell come after one paid any number of times.
    let next = if super::squad::is(paying.part) {
        0
    } else {
        paying.part + 1
    };
    super::pay(s, t, sink, c, next)
}

/// Whether the permanents `player` controls hold at least `x` counters for every
/// `remove_counters_among_x` part in the casting options `costs` of `face` (see CR 118.3,
/// see CR 107.3a).
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_arguments,
    reason = "takes the full casting context needed to evaluate counter candidates"
)]
pub(in crate::casting) fn x_covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: crate::ids::Seat,
    itself: L::Slot,
    face: &vellum_card::Face,
    costs: vellum_card::Castings,
    words: Words,
    x: u64,
) -> bool {
    for option in costs.paid(face, t.keyed_grants()) {
        for part in option.parts() {
            if let CostPart::Chosen(action, chosen) = part
                && matches!(chosen.measure, vellum_card::Measure::ExactlyX)
                && removes(*action).is_some()
            {
                let among = candidates_through(s, t, player, itself, *action, chosen, words);
                if most_x(s, t, among, *action) < x {
                    return false;
                }
            }
        }
    }
    true
}
