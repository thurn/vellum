//! Costs to block (see [CR 509.1d], see [CR 509.1e], see [CR 509.1f]), as "As long as this
//! creature is attacking, creatures can't block unless their controller pays {1} for each of
//! those creatures." makes one: how many creatures a defending player can pay to block with, and
//! the payment once their blockers are chosen.
//!
//! The cost counts the creatures that block, not the attackers each blocks. A cost to block some
//! attackers alone ([`block_tolls`]) is owed once by each creature that blocks one of them, in mana or
//! in life. Life is paid first, so that no mana ability activated for the rest takes it. Blocking taps
//! nothing, so a blocker may tap for mana to pay. The declaration offers no more blockers than
//! can be paid for ([`most`]), so what is chosen can always be paid. Each defending player pays
//! for their own blockers before the next one declares (see CR 802.4). Where another player chose
//! the blockers, the defending player is asked first whether they pay ([`agreement`]).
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

use vellum_card::{ManaCost, Prompt, Purpose, Types};
use vellum_kernel::UnsignedNumber;

use super::attack_agreement::mana_owed;
use super::defenders::{self, chooser};
use super::{attack_parts, blocking_player, can_declare_blockers_as};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::casting::color_for_life::{self, special};
use crate::combat::attack_cost::{can_pay_outright, pay_life};
use crate::continuous::combat_rules::block_tolls::{self, BlockPrice};
use crate::continuous::combat_rules::{
    block_cost, blocking_cost_on, blocking_cost_on_possible, blocking_is_paid_for, times,
};
use crate::continuous::layers;
use crate::continuous::rule_change::as_paid;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::{self, Funds};
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, State};
use crate::table::GameTable;

/// Whether blocking costs `player` something now. The rule applies to every player while a
/// permanent that could make it is on the battlefield, so its condition is read here: "as long as
/// this creature is attacking". A cost too large for this layout to count is one, and so is one of no
/// mana that a resolved effect makes.
#[inline]
pub(super) fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    blocking_is_paid_for(s, t, player)
}

/// Whether some cost to block, of every creature, of one creature or of some attackers, may apply to
/// `player` now, or the blockers they declared owe a cost that is not mana.
#[inline]
pub(super) fn any_in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    mana_in_force(s, t, player) || attack_parts::blocks::declared_owe(s, t, player)
}

/// Whether some cost to block of mana, or of life beside it, may apply to `player` now.
#[inline]
pub(super) fn mana_in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    in_force(s, t, player) || blocking_cost_on_possible(t) || block_tolls::possible(t)
}

/// What the blocks of one player cost them in all: mana, and life that no mana pays for.
#[derive(Clone, Copy)]
struct Owed<L: Layout> {
    mana: ManaCost<L::Mana>,
    life: u64,
}

impl<L: Layout> Owed<L> {
    fn is_zero(&self) -> bool {
        self.mana.is_zero() && self.life == 0
    }

    /// This with `price` paid `n` times.
    fn and(self, price: BlockPrice, n: u64) -> Result<Self, Full> {
        let life = u64::from(price.life).checked_mul(n);
        Ok(Self {
            mana: super::attack_cost::plus(self.mana, times(price.mana, n)?)?,
            life: (life.and_then(|life| life.checked_add(self.life))).ok_or(Full::here())?,
        })
    }
}

/// Whether `player` can pay to block some creature of `attackers` with `blocker`, beside the
/// creatures they declared. Two tests in a game where no creature or attacker has a cost of its own.
#[inline]
pub(super) fn pays_for_a_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    blocker: L::Slot,
    attackers: Bitboard<L::Slot>,
) -> bool {
    !(blocking_cost_on_possible(t) || block_tolls::possible(t))
        || pays_for_one_of(s, t, player, blocker, attackers).unwrap_or(false)
}

#[cold]
#[inline(never)]
fn pays_for_one_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    blocker: L::Slot,
    attackers: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let own = BlockPrice::of_mana(blocking_cost_on(s, t, blocker)?);
    let tolls = block_tolls::owed_by(s, t, player)?;
    if tolls.is_empty() {
        return Ok(most_beside(s, t, player, own, 1, Bitboard::EMPTY).is_some());
    }
    Ok(attackers.any(|attacker| {
        let toll = block_tolls::price(&tolls, blocker, Bitboard::single(attacker));
        super::can_block(s, t, blocker, attacker)
            && (toll.and_then(|toll| own.plus(toll)))
                .is_ok_and(|price| most_beside(s, t, player, price, 1, Bitboard::EMPTY).is_some())
    }))
}

/// The most creatures `player` can pay to block with if they also pay `price`, for `adding` more
/// creatures beside those they declared or for more blocks of a declared one, while the creatures of
/// `tapped` make no mana: `u16::MAX` if blocking costs nothing for each creature, and `None` if they
/// can't pay for those.
#[cold]
#[inline(never)]
pub(super) fn most_beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    price: BlockPrice,
    adding: usize,
    tapped: Bitboard<L::Slot>,
) -> Option<u16> {
    let blocking = blockers(s, player);
    // A cost or a pool too large for this layout is taken as one that can't be paid.
    let own = own_costs(s, t, player, blocking).ok()?.and(price, 1).ok()?;
    let per = BlockPrice::of_mana(block_cost(s, t, player).ok()?);
    let funds = Funds::<L>::of(s, t, player).ok()?;
    let count = u16::try_from(s.each_token(blocking).count() + adding as u64).ok()?;
    let pays = |n: u16| {
        (own.and(per, n.into())).is_ok_and(|total| pays_total(s, t, player, &funds, total, tapped))
    };
    if !pays(count) {
        return None;
    }
    if per.is_zero() {
        return Some(u16::MAX);
    }
    // Each creature more costs more, so the first that can't be paid for ends the search.
    (count..=u16::MAX).take_while(|&n| pays(n)).last()
}

/// Whether `player` can pay for the blocks they declared.
#[cold]
#[inline(never)]
pub(super) fn pays_declared<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    most_beside(s, t, player, BlockPrice::NONE, 0, Bitboard::EMPTY).is_some()
}

/// Whether blocks that cost `mana` and `life` cost less than those the player refused to pay for
/// ([`defenders::most`]). Always, where they refused none.
pub(crate) fn below_refusal<L: Layout, N: UnsignedNumber>(
    s: &State<L>,
    mana: ManaCost<N>,
    life: u64,
) -> bool {
    let most = defenders::most(s);
    most == u8::MAX || (mana_owed(mana) <= most && life <= most.into())
}

/// Whether `funds` pay `total` without the creatures of `tapped`, some of its symbols with life where a
/// rule lets them, beside the life it asks for.
fn pays_total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
    total: Owed<L>,
    tapped: Bitboard<L::Slot>,
) -> bool {
    // "If a cost or effect allows a player to pay an amount of life greater than 0, the player may do
    // so only if their life total is greater than or equal to the amount" (see CR 119.4).
    if !can_pay_outright(s, t, player, total.life) || !below_refusal(s, total.mana, total.life) {
        return false;
    }
    let beside = u16::try_from(total.life).unwrap_or(u16::MAX);
    total.mana.is_zero()
        || color_for_life::payable_so(s, t, player, total.mana, total.life, |left, life| {
            let payment = as_paid(s, t, player, left)?;
            let paying = mana::Paying::NOTHING.owing(beside.saturating_add(life));
            Ok(funds.pays_without_outlets(s, t, payment, tapped, paying))
        })
        .unwrap_or(false)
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
        .map(|(slot, _)| slot)
        .collect();
    let creatures = u8::try_from(s.each_token(creatures).count()).unwrap_or(u8::MAX);
    // A cost or a pool too large for this layout is taken as one that can't be paid.
    let (Ok(per), Ok(funds)) = (block_cost(s, t, player), Funds::<L>::of(s, t, player)) else {
        return 0;
    };
    let pays = |n: u8| {
        times::<L::Mana>(per, n.into()).is_ok_and(|mana| {
            let total = Owed { mana, life: 0 };
            pays_total(s, t, player, &funds, total, Bitboard::EMPTY)
        })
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
        Some(player) if any_in_force(s, t, player) => begin_payment(s, t, sink, player, done),
        _ => Ok(true),
    }
}

/// Whether the blocks `player` declared cost them something.
pub(super) fn owes<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<bool, Full> {
    Ok(any_in_force(s, t, player)
        && (!owed(s, t, player)?.is_zero() || attack_parts::blocks::declared_owe(s, t, player)))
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
    if !owes(s, t, player)? {
        return Ok(true);
    }
    s.settle_question();
    if chooser(s, t, player) != player {
        s.ask(Pending::AgreeToBlock { done });
        return Ok(false);
    }
    pay_all(s, t, sink, player, done)
}

/// Pays all that the declared blocks cost `player`, or asks how to. Returns whether nothing but
/// what is paid after the mana is left ([`attack_parts::blocks::pay_then_next`]).
pub(super) fn pay_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
) -> Result<bool, Full> {
    if attack_parts::blocks::taps_first(s, t, sink, player, done)? {
        return Ok(false);
    }
    pay_owed(s, t, sink, player, done)
}

/// The creatures of `player` declared as blockers.
pub(super) fn blockers<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocking() && s.controller(slot) == player)
        .collect()
}

/// What the blocks `player` has declared cost them in all.
fn owed<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<Owed<L>, Full> {
    let blocking = blockers(s, player);
    let per = BlockPrice::of_mana(block_cost(s, t, player)?);
    own_costs(s, t, player, blocking)?.and(per, s.each_token(blocking).count())
}

/// What the creature in `slot`, a declared blocker of `player`, costs for itself and for the attackers
/// it blocks.
pub(super) fn price_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<BlockPrice, Full> {
    let blocked = s.object(slot).blocked_attackers().iter().collect();
    let tolls = block_tolls::owed_by(s, t, player)?;
    BlockPrice::of_mana(blocking_cost_on(s, t, slot)?)
        .plus(block_tolls::price(&tolls, slot, blocked)?)
}

/// What the creatures of `blocking` cost `player` themselves to block with ([`blocking_cost_on`]), and
/// what each owes for the attackers it blocks ([`block_tolls`]).
fn own_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    blocking: Bitboard<L::Slot>,
) -> Result<Owed<L>, Full> {
    let mut sum = Owed {
        mana: times(ManaCost::NONE, 0)?,
        life: 0,
    };
    let tolls = block_tolls::owed_by(s, t, player)?;
    if tolls.is_empty() && !blocking_cost_on_possible(t) {
        return Ok(sum);
    }
    for &slot in s.battlefield() {
        if blocking.contains(slot) {
            let blocked = s.object(slot).blocked_attackers().iter().collect();
            let each = BlockPrice::of_mana(blocking_cost_on(s, t, slot)?)
                .plus(block_tolls::price(&tolls, slot, blocked)?)?;
            sum = sum.and(each, s.multiplicity(slot))?;
        }
    }
    Ok(sum)
}

/// The question of [`Pending::AgreeToBlock`]: whether the defending player pays for the blocks
/// that another player chose for them. That player chooses only how the creatures block, and
/// nothing makes a player pay a cost to block (see [CR 509.1c]): "If a creature can't block unless
/// a player pays a cost, that player is not required to pay that cost".
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[cold]
#[inline(never)]
pub(crate) fn agreement<L: Layout>(s: &State<L>, t: &GameTable) -> Result<Decision<L>, Full> {
    let player = blocking_player(s).expect("a player whose blocks cost mana");
    let owed = owed(s, t, player)?;
    let life = u16::try_from(owed.life).unwrap_or(u16::MAX);
    let cost = (owed.mana).map_generic(UnsignedNumber::to_u8_saturating);
    // What is neither mana nor life is said by the blockers the question is about.
    let prompt = if owed.is_zero() {
        Prompt::new(Purpose::May)
    } else if owed.mana.is_zero() {
        Prompt::new(Purpose::UnlessPaysLife).count(life)
    } else if life > 0 {
        Prompt::new(Purpose::UnlessPays).cost(cost).count(life)
    } else {
        Prompt::new(Purpose::MayPay).cost(cost)
    };
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let decision = Decision::options(player, DecisionKind::YesNo, options, prompt);
    Ok(if owed.is_zero() {
        decision.about(blockers(s, player))
    } else {
        decision
    })
}

/// Answers the question of [`Pending::AgreeToBlock`], `done` being the defending players who
/// declared before. With `yes` the player pays, as for blocks of their own choice. Otherwise the
/// declaration is illegal, so it is taken back and made again (see [CR 509.1]): "the game returns
/// to the moment before the declaration". The next blocks proposed cost less mana, less life and fewer
/// permanents than the largest of the three in those refused, so the refusals end with blocks that are free or paid for. A
/// creature whose block of one attacker was refused may still block another for free.
///
/// [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    yes: bool,
) -> Result<(), Full> {
    let player = blocking_player(s).expect("a player whose blocks cost mana");
    if yes {
        s.settle_question();
        if s.shares_turns() {
            let agreed = done.union(PlayerSet::only(player));
            return super::block_team::agree(s, t, sink, player, agreed);
        }
        if pay_all(s, t, sink, player, done)? {
            attack_parts::blocks::pay_then_next(s, t, sink, done)?;
        }
        return Ok(());
    }
    let refused = owed(s, t, player)?;
    let life = u8::try_from(refused.life).unwrap_or(u8::MAX);
    let permanents = attack_parts::blocks::count_owed(s, t, player);
    let most = (mana_owed(refused.mana).max(life))
        .max(permanents)
        .saturating_sub(1);
    if s.shares_turns() {
        return super::block_team::declare_again(s, t, sink, player, done, most);
    }
    super::departed::withdraw_blocks(s, PlayerSet::only(player));
    layers::refresh(s, t, sink)?;
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most,
    });
    if can_declare_blockers_as(s, t, player) {
        Ok(())
    } else {
        super::blocks::next_declaration(s, t, sink, done)
    }
}

/// Pays the mana and life in the total cost to block, or asks how to, as [`pay_or_ask`] does. The life
/// is paid at once.
pub(super) fn pay_owed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
) -> Result<bool, Full> {
    let owed = owed(s, t, player)?;
    pay_life(s, t, sink, player, owed.life)?;
    let owed = owed.mana;
    if owed.is_zero() {
        s.end_event();
        return Ok(true);
    }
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
        attack_parts::blocks::pay_then_next(s, t, sink, done)?;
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
        attack_parts::blocks::pay_then_next(s, t, sink, done)
    } else {
        s.ask(Pending::PayingToBlock { remaining, done });
        Ok(())
    }
}
