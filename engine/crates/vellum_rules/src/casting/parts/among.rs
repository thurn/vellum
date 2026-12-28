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
//! Implements: none. Pays a part as the enclosing module does (see CR 601.2h).

use super::{
    Bitboard, CastStep, Casting, CostAction, CostPart, CounterKind, Decision, Full, GameTable,
    Layout, Opt, Paid, PayingObjects, Pending, Sink, State, candidates_through, itself, part_paid,
    step, top,
};
use crate::card::Words;
use crate::game::Game;
use crate::layout::Queue as _;
use crate::zones::counters::any;

/// The kind of counter a part takes from the permanents chosen for it, or `None` for a counter of
/// any kind.
#[derive(Clone, Copy)]
pub(super) struct Taken(pub(super) Option<CounterKind>);

/// The counters `action` takes from the permanents chosen for it, if it takes any.
pub(super) fn removes(action: CostAction) -> Option<Taken> {
    if let CostAction::RemoveCounter(kind) = action {
        Some(Taken(kind))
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
    among: Bitboard<L::Slot>,
    kind: Option<CounterKind>,
) -> u64 {
    s.sum_objects(among, |slot| any::on(s, slot, kind))
}

/// The largest X that `able`, the permanents or cards that could pay it, allow for a part that
/// does `action` to exactly X of them ([`vellum_card::Measure::ExactlyX`]): the number of them, or
/// of the counters on them together where the part removes X counters from among them
/// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully." A payment counts the counters left to remove in a `u8`, so no larger X is offered.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn most_x<L: Layout>(
    s: &State<L>,
    able: Bitboard<L::Slot>,
    action: CostAction,
) -> u64 {
    match removes(action) {
        Some(Taken(kind)) => total(s, able, kind).min(u64::from(u8::MAX)),
        None => s.count_objects(able),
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
    let Some(Taken(kind)) = removes(*action) else {
        unreachable!("a part paid with counters");
    };
    let words: Words = s.entry_words(entry);
    let among = candidates_through(s, t, c.player, itself(entry), *action, chosen, words);
    let one_payment = total(s, among, kind) <= u64::from(left)
        || (among.count() < 2 && among.all(|slot| any::only_kind(s, slot, kind).is_some()));
    // For an alternate payment, even a sole candidate identifies the payment in a
    // replay. A one-answer decision is silent in play (see CR 601.2h).
    if left > 0 && (!one_payment || c.cost_choice().is_some()) {
        c.step = CastStep::Objects(PayingObjects::start(index, left));
        s.ask(Pending::Casting(c));
        return Ok(true);
    }
    for slot in s.in_game_order(t, among)?.iter().copied() {
        while left > 0 && any::on(s, slot, kind) > 0 {
            // One of a stack of identical tokens has its own share of the counters.
            let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            for &each in CounterKind::ALL {
                let has = any::on(s, one, Some(each));
                if has > 0 && kind.is_none_or(|kind| kind == each) {
                    let n = u8::try_from(has).map_or(left, |has| has.min(left));
                    take(s, t, sink, one, each, n)?;
                    left -= n;
                }
            }
            if one == slot {
                break;
            }
        }
    }
    Ok(false)
}

/// Removes `n` counters of `kind` from the permanent in `slot`, in one event.
fn take<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    kind: CounterKind,
    n: u8,
) -> Result<(), Full> {
    let object = s.object_ref(slot);
    any::remove_counted(&mut Game::new(s, t, sink), object, kind, n.into())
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
    match (removes(action), step(c).chosen.sole()) {
        (Some(Taken(kind)), Some(slot)) => any::question(s, c.player, slot, kind, false),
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
    kind: Option<CounterKind>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let mut paying = step(&c);
    let (one, kind) = if let Some(picked) = paying.chosen.sole() {
        let kind = any::answered(option).expect("a cost's removal has no Done");
        paying.chosen = Bitboard::EMPTY;
        (picked, kind)
    } else {
        let slot = object.expect("a permanent to take a counter from");
        let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
        let Some(only) = any::only_kind(s, one, kind) else {
            paying.chosen = Bitboard::single(one);
            c.step = CastStep::Objects(paying);
            s.ask(Pending::Casting(c));
            return Ok(());
        };
        (one, only)
    };
    take(s, t, sink, one, kind, 1)?;
    // The filter is read of the permanents as they are now, without the counter.
    crate::continuous::layers::refresh(s, t, sink)?;
    if pay_or_ask(s, t, sink, c, paying.part, paying.left - 1)? {
        return Ok(());
    }
    super::pay(s, t, sink, c, paying.part + 1)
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
                if most_x(s, among, *action) < x {
                    return false;
                }
            }
        }
    }
    true
}
