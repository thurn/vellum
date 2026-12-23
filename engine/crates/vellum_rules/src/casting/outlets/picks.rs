//! Choosing the permanents an outlet's cost takes in the middle of a payment, one at a time: an
//! outlet may sacrifice one permanent or tap one or more, as "Tap two untapped creatures you
//! control: Add one mana of any color" does. Each permanent offered can still be followed by
//! the rest of the outlet's cost, a color and the rest of the payment.
//!
//! Implements: none. Chooses what an outlet's cost takes during a payment (CR 605.3a).

use crate::bitboard::Bitboard;
use crate::card::ObjectAbility;
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana::Outlet;
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, OutletPaid, OutletPayment, Pending, State};
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{
    Keeps, casting_keeps, choose_color, kinds, outcome_keeping, outlet, paid_with_itself, simulate,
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
    if paid.count() < o.takes {
        for next in collapse(s, o.fodder & !paid).sorted(|slot| slot) {
            if completes(s, t, o, paid, next, cost, keeps)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    for color in kinds(o) {
        if outcome_keeping(s, t, o, paid, color, cost, keeps)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The permanents outlet `o` may take next, those in `paid` taken, one for each set of
/// interchangeable ones, with `cost` still payable after.
pub(in crate::casting) fn takes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut out = Bitboard::EMPTY;
    for next in collapse(s, o.fodder & !paid).sorted(|slot| slot) {
        if completes(s, t, o, paid, next, cost, keeps)? {
            out.insert(next);
        }
    }
    Ok(out)
}

/// Whether outlet `o` may take any permanents with `cost` still payable after: [`takes`] not
/// empty, stopping at the first permanents and color that keep it payable.
pub(super) fn takes_any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    for next in collapse(s, o.fodder).sorted(|slot| slot) {
        if completes(s, t, o, Bitboard::EMPTY, next, cost, keeps)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The permanent among `able` ([`takes`]) that outlet `o` takes next without a question, those
/// in `paid` taken: the first under `greedy`, where only one is offered, or where the outlet
/// must take every permanent left.
pub(super) fn forced_pick<L: Layout>(
    s: &State<L>,
    o: &Outlet<L>,
    able: Bitboard<L::Slot>,
    paid: Bitboard<L::Slot>,
    greedy: bool,
) -> Option<L::Slot> {
    let left = u64::from(o.takes - paid.count());
    if greedy || able.count() == 1 || s.count_objects(o.fodder & !paid) == left {
        return Some(
            able.min(|slot| slot)
                .expect("an outlet offered takes a permanent"),
        );
    }
    None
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
        let o = outlet(s, t, c.player, slot, ability, paid_with_itself(s, t));
        if paid.count() == o.takes {
            return choose_color(s, t, sink, c, slot, ability, paid, payment, greedy);
        }
        let able = takes(s, t, &o, paid, payment.remaining(), &casting_keeps(t, &c))?;
        let Some(next) = forced_pick(s, &o, able, paid, greedy) else {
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
