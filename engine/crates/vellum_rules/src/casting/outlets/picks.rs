//! Choosing the objects an outlet's cost takes in the middle of a payment, one at a time: an
//! outlet may sacrifice one permanent, tap one or more, as "Tap two untapped creatures you
//! control: Add one mana of any color" does, or exile cards from a graveyard, as forage does.
//! Where a cost can be paid in several ways, the first object chosen says which. Each object
//! offered can still be followed by
//! the rest of the outlet's cost, a color and the rest of the payment.
//!
//! Implements: none. Chooses what an outlet's cost takes during a payment (CR 605.3a).

use crate::bitboard::Bitboard;
use crate::card::{CostAction, ObjectAbility};
use crate::decision::Opt;
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::mana::{Made, Outlet};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, FirstColors, OutletPaid, OutletPayment, Pending, State};
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{
    Keeps, casting_keeps, choose_color, evidence, kinds, outcome_keeping, paid_whole,
    paid_with_itself, payees, simulate, ways,
};

/// Whether outlet `o`, its cost taking the permanents in `paid`, the one in `next` and any
/// others it needs, can add a color with `cost` still payable after, stopping at the first way.
fn completes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    next: L::Slot,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    if L::Multiplicity::SUPPORTED && o.takes > 1 && s.multiplicity(next) > 1 {
        // One token of the stack pays, so the rest of the stack can pay too.
        let mut one = next;
        let after = simulate(s, t, |after, sink| {
            one = split_one(after, sink, next)?;
            Ok(())
        })?;
        return completes(&after, t, o, paid, one, cost, keeps);
    }
    let mut paid = paid;
    paid.insert(next);
    if let Some(n) = o.evidence() {
        return evidence::completes(s, t, s.controller(o.slot), o, n, paid, cost, keeps);
    }
    if paid.one_per_stack().count() < o.takes && o.action == CostAction::Exile {
        // Which other cards go matters only to a cost that takes certain cards from the
        // graveyard too. There are many sets of them, so only the first cards and the last are
        // tried, which keep any one card such a cost needs.
        let mut cards = o.fodder.one_per_stack().sorted(|slot| slot);
        for _ in 0..2 {
            let mut whole = paid;
            for &card in &cards {
                if whole.one_per_stack().count() < o.takes {
                    whole.insert(card);
                }
            }
            if adds_enough(s, t, o, whole, cost, keeps)? {
                return Ok(true);
            }
            cards.reverse();
        }
        return Ok(false);
    }
    if paid.one_per_stack().count() < o.takes {
        for next in collapse(s, o.fodder & !paid)
            .one_per_stack()
            .sorted(|slot| slot)
        {
            if completes(s, t, o, paid, next, cost, keeps)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    adds_enough(s, t, o, paid, cost, keeps)
}

/// Whether outlet `o`, its cost taking the objects in `paid`, can add mana with `cost` still
/// payable after.
pub(super) fn adds_enough<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    if o.printed.is_for_chosen_player() {
        return payees::any(s, t, o, paid, cost, keeps);
    }
    for color in kinds(o) {
        for made in Made::completions(o.printed, FirstColors::NONE, color) {
            if outcome_keeping(s, t, o, paid, made, cost, keeps)?.is_some() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The objects the outlet with these `ways` to pay its cost may take next, those in `paid`
/// taken, one for each set of interchangeable ones, with `cost` still payable after.
pub(super) fn takes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ways: &[Outlet<L>],
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut out = Bitboard::EMPTY;
    for o in ways {
        for next in collapse(s, o.fodder & !paid)
            .one_per_stack()
            .sorted(|slot| slot)
        {
            if completes(s, t, o, paid, next, cost, keeps)? {
                out.insert(next);
            }
        }
    }
    Ok(out)
}

/// Whether the outlet with these `ways` to pay its cost may take any objects with `cost` still
/// payable after: [`takes`] not empty, stopping at the first objects and color that keep it
/// payable. One that takes none is asked only whether it can add its mana.
pub(in crate::casting) fn takes_any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ways: &[Outlet<L>],
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    for o in ways {
        if o.takes == 0 && adds_enough(s, t, o, Bitboard::EMPTY, cost, keeps)? {
            return Ok(true);
        }
        for next in collapse(s, o.fodder).one_per_stack().sorted(|slot| slot) {
            if completes(s, t, o, Bitboard::EMPTY, next, cost, keeps)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The object among `able` ([`takes`]) that an outlet takes next without a question, those in
/// `paid` taken: the first of the first of its `ways` under `greedy`, the one object where only
/// one is offered, or any where the outlet must take every object left.
pub(super) fn forced_pick<L: Layout>(
    s: &State<L>,
    ways: &[Outlet<L>],
    able: Bitboard<L::Slot>,
    paid: Bitboard<L::Slot>,
    greedy: bool,
) -> Option<L::Slot> {
    let takes_rest = if let [o] = ways {
        s.each_token(o.fodder & !paid).count() == u64::from(o.takes - paid.one_per_stack().count())
    } else {
        false
    };
    if !greedy && able.one_per_stack().count() != 1 && !takes_rest {
        return None;
    }
    let first = ways.iter().find_map(|o| (able & o.fodder).min(|slot| slot));
    Some(first.expect("an outlet offered takes an object"))
}

/// Begins activating the outlet `ability` of the permanent in `slot` during the payment:
/// asks which permanents it takes ([`CastStep::Outlet`]), but for those that [`forced_pick`]
/// takes without a question.
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn begin_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    payment: OutletPayment<L>,
    greedy: bool,
) -> Result<(), Full> {
    let none = Bitboard::EMPTY;
    pick(s, t, sink, c, slot, ability, none, payment, greedy)
}

/// Adds the permanent in `next`, which the payer chose, to those the outlet takes, and goes on.
#[allow(clippy::too_many_arguments)]
pub(super) fn perform_pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    mut paid: Bitboard<L::Slot>,
    next: L::Slot,
    payment: OutletPayment<L>,
) -> Result<(), Full> {
    paid.insert(split_one(s, sink, next)?);
    pick(s, t, sink, c, slot, ability, paid, payment, false)
}

#[allow(clippy::too_many_arguments)]
fn pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    mut paid: Bitboard<L::Slot>,
    payment: OutletPayment<L>,
    greedy: bool,
) -> Result<(), Full> {
    loop {
        let paying = crate::mana::Paying::entry(s, t, super::top(s), false)
            .repeating(!c.replicates.is_zero());
        let exclude = paid_with_itself(s, t);
        let ways = ways(s, t, c.player, slot, ability, paid, exclude, paying);
        if let Some((o, n)) = evidence::collecting(&ways) {
            let cost = payment.remaining();
            let options =
                evidence::options(s, t, c.player, o, n, paid, cost, &casting_keeps(s, t, &c)?)?;
            match evidence::forced(options.as_slice(), greedy) {
                Some(Opt::Object(next)) => {
                    paid.insert(next);
                    continue;
                }
                Some(_) => {
                    return choose_color(
                        s,
                        t,
                        sink,
                        c,
                        slot,
                        ability,
                        paid,
                        FirstColors::NONE,
                        payment,
                        greedy,
                    );
                }
                None => {
                    c.step = CastStep::Outlet {
                        slot,
                        ability,
                        paid: OutletPaid::of(paid),
                        payment,
                    };
                    s.ask(Pending::Casting(c));
                    return Ok(());
                }
            }
        }
        if paid_whole(&ways, paid, false).is_some() {
            return choose_color(
                s,
                t,
                sink,
                c,
                slot,
                ability,
                paid,
                FirstColors::NONE,
                payment,
                greedy,
            );
        }
        let able = takes(
            s,
            t,
            &ways,
            paid,
            payment.remaining(),
            &casting_keeps(s, t, &c)?,
        )?;
        let Some(next) = forced_pick(s, &ways, able, paid, greedy) else {
            c.step = CastStep::Outlet {
                slot,
                ability,
                paid: OutletPaid::of(paid),
                payment,
            };
            s.ask(Pending::Casting(c));
            return Ok(());
        };
        paid.insert(split_one(s, sink, next)?);
    }
}
