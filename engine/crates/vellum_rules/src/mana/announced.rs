//! Mana abilities with {X} in their cost ([`announces_x`]), as "{X}, {T}, Sacrifice this artifact:
//! Add X mana in any combination of colors." A payment announces the least X it needs, and at
//! priority the player announces it before paying anything.
//!
//! The ability uses no stack, so nothing keeps its X but the payment in progress (see
//! [CR 605.3b]): "An activated mana ability doesn’t go on the stack, so it can’t be targeted,
//! countered, or otherwise responded to."
//!
//! Implements: none. Announces the X of the mana abilities that `mana::pay` implements.
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use std::ops::RangeInclusive;

use vellum_card::{Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;

use super::changes::MatchingChanges;
use super::pool::Funds;
use super::priority::mana_price;
use super::raised::kept_from_price;
use crate::bitboard::Bitboard;
use crate::card::{Ability, ObjectAbility};
use crate::casting::affordable_x_options;
use crate::continuous::ability_cost::Begins;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::Layout;
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{GameTable, MOST_X_IN_PAYMENT, announces_x};

/// The most X a payment announces where an effect changes what the source makes.
const MOST_X_CHANGED: u8 = 4;

/// Each X a payment may announce for `a`, an activation of its own: only 0 for an ability with no
/// {X}. An X of 0 makes no mana, so none is planned for one that has it. Where an effect in
/// `changes` multiplies or replaces what the source makes, each unit is a choice of its own whose
/// copies are of one kind, so fewer are planned: the ways to choose them grow as a power of X.
#[inline]
pub(super) fn in_payment<S: SlotId>(
    a: &Ability,
    changes: &MatchingChanges<S>,
) -> RangeInclusive<u8> {
    if !announces_x(a) {
        0..=0
    } else if changes.multiplier > 1 || changes.can_replace() {
        1..=MOST_X_CHANGED
    } else {
        1..=MOST_X_IN_PAYMENT
    }
}

/// Asks `player` for the X of `ability`, `a`, of the permanent in `slot`, which they activate at
/// priority: any whose price they can pay, 0 among them. The question is asked as the action runs
/// ([`answer`]), and [`asks`] says that it does. 0, unasked, for an ability with no {X}.
#[inline]
pub(super) fn ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
) -> Result<u8, Full> {
    if announces_x(a) {
        ask_x(s, t, sink, player, slot, (ability, a))
    } else {
        Ok(0)
    }
}

#[cold]
#[inline(never)]
fn ask_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
) -> Result<u8, Full> {
    let funds = Funds::of(s, t, player)?;
    let kept = kept_from_price(s, t, player, slot, ability, a);
    let options = affordable_x_options::<L>(0, |x| {
        // The price of a mana ability is kept in a byte.
        let Ok(x) = u8::try_from(x) else {
            return Ok(false);
        };
        let price = mana_price(s, t, player, slot, ability, a, x, Begins::Counted);
        Ok(super::price::pays(
            s,
            t,
            &funds,
            player,
            price,
            kept,
            (slot, a),
        ))
    })?;
    let d = Decision::options(player, DecisionKind::X, options, Prompt::new(Purpose::X))
        .about(Bitboard::single(slot));
    let Some(Opt::Number(x)) = d.candidates.option(answer(s, sink, &d)?) else {
        unreachable!("a number among the numbers offered");
    };
    Ok(x.to_u8_saturating())
}

/// Whether the priority action `option` activates a mana ability that asks for its X ([`ask`]).
pub(super) fn asks<L: Layout>(s: &State<L>, t: &GameTable, option: Option<Opt<L>>) -> bool {
    let Some(Opt::Activate { slot, ability }) = option else {
        return false;
    };
    s.abilities(t, slot)
        .any(|(id, a)| id == ability && announces_x(a))
}
