//! Costs to block (see [CR 509.1d], see [CR 509.1e], see [CR 509.1f]), as "As long as this
//! creature is attacking, creatures can't block unless their controller pays {1} for each of
//! those creatures." makes one: how many creatures a defending player can pay to block with, and
//! the payment once their blockers are chosen.
//!
//! The cost counts the creatures that block, not the attackers each blocks. Blocking taps
//! nothing, so a blocker may tap for mana to pay. The declaration offers no more blockers than
//! can be paid for ([`most`]), so what is chosen can always be paid. Each defending player pays
//! for their own blockers before the next one declares (see CR 802.4).
//!
//! Every function here is reached only in a game with [`Capability::CombatRequirements`] and,
//! but for a test of the rules in force, is out of line.
//!
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//! [CR 509.1e]: https://yawgatog.com/resources/magic-rules/#R5091e
//! [CR 509.1f]: https://yawgatog.com/resources/magic-rules/#R5091f
//!
//! Implements: none. The combat module declares the rules of declaring blockers.
//!
//! [`Capability::CombatRequirements`]: crate::table::Capability::CombatRequirements

use vellum_card::{ManaCost, Types};

use super::blocking_player;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::casting::color_for_life::{self, special};
use crate::continuous::combat_rules::{block_cost, combat_rules_for, times};
use crate::continuous::rule_change::as_paid;
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, RuleKind, State};
use crate::table::GameTable;

/// Whether blocking costs `player` something now. The rule applies to every player while a
/// permanent that could make it is on the battlefield, so its condition is read here: "as long as
/// this creature is attacking". A cost too large for this layout to count is one.
#[inline]
pub(super) fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !(combat_rules_for(s, t, player).common(t.rules_of(RuleKind::BlockCost))).is_empty()
        && block_cost(s, t, player).map_or(true, |cost| !cost.is_zero())
}

/// The most creatures `player` can pay to block with: every one while blocking costs nothing.
#[inline]
pub(super) fn most<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u8 {
    if in_force(s, t, player) {
        most_paid_for(s, t, player)
    } else {
        u8::MAX
    }
}

/// [`most`] while blocking costs something.
#[cold]
#[inline(never)]
fn most_paid_for<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u8 {
    let creatures = s
        .permanents_with_derived()
        .filter(|(_, d)| d.controller == player && d.types.contains(Types::CREATURE))
        .count();
    let creatures = u8::try_from(creatures).unwrap_or(u8::MAX);
    // A cost or a pool too large for this layout is taken as one that can't be paid.
    let (Ok(per), Ok(funds)) = (block_cost(s, t, player), Funds::<L>::of(s, t, player)) else {
        return 0;
    };
    let pays = |n: u8| {
        times::<L::Mana>(per, n.into())
            .and_then(|total| {
                color_for_life::payable_so(s, t, player, total, 0, |left, life| {
                    let payment = as_paid(s, t, player, left)?;
                    Ok(funds.pays_without_outlets(
                        s,
                        t,
                        payment,
                        Bitboard::EMPTY,
                        mana::Paying::NOTHING.owing(life),
                    ))
                })
            })
            .unwrap_or(false)
    };
    // Each creature more costs more, so the first that can't be paid for ends the search.
    (1..=creatures).take_while(|&n| pays(n)).last().unwrap_or(0)
}

/// Pays the total cost to block for the creatures that the player ending their declaration chose
/// (see [CR 509.1d]): "the defending player determines the total cost to block." Returns whether
/// nothing is left to pay; otherwise it asks how to pay it, and [`pay`] goes on. `done` holds the
/// defending players who declared before.
///
/// One plan is paid without asking; several, or paying by hand, are asked one answer at a time
/// (see [CR 509.1e]): "If any of the costs require mana, the defending player then has a chance
/// to activate mana abilities".
///
/// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
/// [CR 509.1e]: https://yawgatog.com/resources/magic-rules/#R5091e
#[inline]
pub(super) fn pay_or_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<bool, Full> {
    match blocking_player(s) {
        Some(player) if in_force(s, t, player) => begin_payment(s, t, sink, player, done),
        _ => Ok(true),
    }
}

#[cold]
#[inline(never)]
fn begin_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
) -> Result<bool, Full> {
    let blockers: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocking() && s.controller(slot) == player)
        .collect();
    let owed: ManaCost<L::Mana> = times(block_cost(s, t, player)?, s.count_objects(blockers))?;
    if owed.is_zero() {
        return Ok(true);
    }
    s.settle_question();
    let paying = ColorForLife::Blocking {
        player,
        cost: owed,
        done,
    };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(false);
    };
    pay_mana(s, t, sink, player, done, paid.left_of(owed))
}

/// Continue this defender's declaration after choosing how many symbols to pay with life.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
    owed: ManaCost<L::Mana>,
) -> Result<(), Full> {
    if pay_mana(s, t, sink, player, done, owed)? {
        super::blocks::next_declaration(s, t, sink, done)?;
    }
    Ok(())
}

fn pay_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
    owed: ManaCost<L::Mana>,
) -> Result<bool, Full> {
    if owed.is_zero() {
        s.end_event();
        return Ok(true);
    }
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = owed;
        let plans = face_down::plans(
            s,
            t,
            sink,
            player,
            &mut as_paid,
            greedy,
            mana::Paying::NOTHING,
        )?;
        debug_assert!(!plans.is_empty(), "a block offered is paid for");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, as_paid, plan, mana::Paying::NOTHING)?;
            s.end_event();
            return Ok(true);
        }
    }
    s.ask(Pending::PayingToBlock {
        remaining: owed,
        done,
    });
    Ok(false)
}

/// The question of paying what is left of the cost to block, `remaining`: a plan, or under
/// manual payment the next source (§10).
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
) -> Result<Decision<L>, Full> {
    let player = blocking_player(s).expect("a player who pays to block");
    face_down::special_action_payment(s, t, sink, player, remaining, mana::Paying::NOTHING)
}

/// Applies an answer to the question of paying the cost to block, then goes on to the next
/// declaration once all of it is paid (see [CR 509.1f]): "Once the player has enough mana in
/// their mana pool, they pay all costs in any order. Partial payments are not allowed."
///
/// [CR 509.1f]: https://yawgatog.com/resources/magic-rules/#R5091f
#[cold]
#[inline(never)]
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
    done: PlayerSet,
    option: Opt<L>,
) -> Result<(), Full> {
    let player = blocking_player(s).expect("a player who pays to block");
    let remaining =
        face_down::pay_mana(s, t, sink, player, remaining, option, mana::Paying::NOTHING)?;
    if remaining.is_zero() {
        s.end_event();
        super::blocks::next_declaration(s, t, sink, done)
    } else {
        s.ask(Pending::PayingToBlock { remaining, done });
        Ok(())
    }
}
