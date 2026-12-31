//! Costs to block that are not mana (see [CR 509.1d]), as "This creature can't attack or block unless
//! you tap an untapped creature you control not declared as an attacking or blocking creature this
//! combat." makes one ([`Governed::AttackOrBlockCostPart`]): the permanents owed for a declaration of
//! blockers, and the question of which pay them.
//!
//! The declaration offers no block that leaves the cost unpayable (`requirements::blocks`), and each
//! defending player pays for their own blockers before the next one declares, or in a team that blocks
//! together once the last of them has declared ([`block_team`]): creatures to tap before any
//! mana ([`super::tapped`]), and the rest after it.
//!
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//!
//! Implements: none. The combat module declares the rules of declaring blockers.

use vellum_card::Governed;

use super::tapped::{Pays, taps};
use super::{Owed, assigned, listed, owed_by, pay_with, question};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::attacking;
use crate::combat::block_cost::{self, blockers};
use crate::combat::block_team;
use crate::combat::blocks::next_declaration;
use crate::combat::defenders::{self, declaring};
use crate::continuous::combat_rules::block_tolls::BlockPrice;
use crate::continuous::combat_rules::combat_rules_on;
use crate::continuous::layers;
use crate::decision::Decision;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game makes blocking cost something that is not mana.
#[inline]
pub(in crate::combat) fn possible(t: &GameTable) -> bool {
    let of_kind = t.rules_of(RuleKind::AttackCostPart);
    !of_kind.is_empty()
        && (of_kind.iter()).any(|id| matches!(t.rule(id).what, Governed::AttackOrBlockCostPart(_)))
}

/// Whether the creature in `slot` can't block unless its controller pays such a cost. No requirement
/// to block makes a player pay it (see [CR 509.1c]): "If a creature can't block unless a player pays a
/// cost, that player is not required to pay that cost".
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
pub(in crate::combat) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    possible(t)
        && (combat_rules_on(s, t, slot)
            .common(t.rules_of(RuleKind::AttackCostPart))
            .iter())
        .any(|id| matches!(t.rule(id).what, Governed::AttackOrBlockCostPart(_)))
}

/// What the creatures `player` declared as blockers owe, with those of `adding`, a stack being listed
/// once for each of its tokens that blocks.
fn owed<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, adding: &[L::Slot]) -> Vec<Owed<L>> {
    let declared: Vec<L::Slot> = listed(s, blockers(s, player));
    let blocking: Vec<L::Slot> = declared.into_iter().chain(adding.iter().copied()).collect();
    owed_by(s, t, player, &blocking, true)
}

/// Whether `visit` holds for some set of permanents that pays what the blockers `player` declared and
/// those of `adding` owe, a stack of tokens being listed once for each token taken. It is asked once,
/// of no permanent, where they owe nothing, and never where nothing can pay all of it.
pub(in crate::combat) fn any_way<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    adding: &[L::Slot],
    visit: &mut dyn FnMut(&[L::Slot]) -> bool,
) -> bool {
    if !possible(t) {
        return visit(&[]);
    }
    let owed = owed(s, t, player, adding);
    let most = defenders::most(s);
    // Fewer than the player has refused to pay for blocks chosen for them.
    (most == u8::MAX || owed.len() <= usize::from(most))
        && super::any_way(s, &owed, adding, &[], visit)
}

/// Whether `player` can pay what is not mana of all that the blockers they declared and those of
/// `adding` cost, and also the mana for those declared with none of the creatures tapped for the rest.
/// After a refusal it takes fewer permanents than those refused ([`defenders::most`]).
pub(in crate::combat) fn payable_beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    adding: &[L::Slot],
) -> bool {
    !possible(t)
        || any_way(s, t, player, adding, &mut |way| {
            way.is_empty() || !block_cost::mana_in_force(s, t, player) || {
                let tapped = way.iter().copied().collect();
                let (price, count) = (BlockPrice::NONE, adding.len());
                block_cost::most_beside(s, t, player, price, count, tapped).is_some()
            }
        })
}

/// How many permanents the blockers `player` declared owe together.
pub(in crate::combat) fn count_owed<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u8 {
    if possible(t) {
        u8::try_from(owed(s, t, player, &[]).len()).unwrap_or(u8::MAX)
    } else {
        0
    }
}

/// Asks for the creatures that the declared blockers owe, if they owe any to be tapped, before any
/// mana is paid ([`super::tapped`]). Returns whether it asked, or took the blocks back.
pub(in crate::combat) fn taps_first<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
) -> Result<bool, Full> {
    if !possible(t) || !taps(&owed(s, t, player, &[])) {
        return Ok(false);
    }
    ask(s, t, sink, player, done)?;
    Ok(true)
}

/// Whether the blockers `player` declared owe anything that is not mana.
pub(in crate::combat) fn declared_owe<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    possible(t) && !owed(s, t, player, &[]).is_empty()
}

/// Goes on once any mana that the declared blocks cost is paid: asks the defending player for the
/// permanents they owe, or goes on to the next declaration when they owe none. `done` holds the
/// defending players who declared before.
///
/// The blockers were chosen while all of it could be paid. A permanent that would have paid may have
/// been sacrificed for mana since. Then the blocks are taken back and declared again, of what can still
/// be paid for (see [CR 509.1]): "the declaration is illegal; the game returns to the moment before
/// the declaration".
///
/// [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
pub(in crate::combat) fn pay_then_next<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    if possible(t)
        && let Some(player) = declaring(s, done)
        && let owed = owed(s, t, player, &[])
        && !owed.is_empty()
        // Those were tapped before the mana was paid.
        && !taps(&owed)
    {
        ask(s, t, sink, player, done)
    } else {
        next_declaration(s, t, sink, done)
    }
}

#[cold]
#[inline(never)]
fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
) -> Result<(), Full> {
    s.settle_question();
    if payable_beside(s, t, player, &[]) {
        s.ask(Pending::PayingPartsToBlock {
            picked: Bitboard::EMPTY,
            done,
        });
        return Ok(());
    }
    block_team::declare_again(s, t, sink, player, done, u8::MAX)
}

/// The question of [`Pending::PayingPartsToBlock`]: the next permanent that pays, among those that
/// leave the rest payable.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    picked: Bitboard<L::Slot>,
    done: PlayerSet,
) -> Decision<L> {
    let player = declaring(s, done).expect("a player who pays to block");
    let pays = |tapped| {
        let price = BlockPrice::NONE;
        Ok(block_cost::most_beside(s, t, player, price, 0, tapped).is_some())
    };
    let mana = block_cost::mana_in_force(s, t, player);
    let pays: Option<Pays<'_, L>> = mana.then_some(&pays);
    question(s, player, &owed(s, t, player, &[]), picked, pays)
}

/// Answers [`Pending::PayingPartsToBlock`] with the permanent in `slot`: asks for the next one, or pays
/// with all of them at once and goes on to the next declaration.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (mut picked, done): (Bitboard<L::Slot>, PlayerSet),
    slot: L::Slot,
) -> Result<(), Full> {
    picked.insert(crate::zones::tokens::stack::split_one(s, sink, slot)?);
    let player = declaring(s, done).expect("a player who pays to block");
    let owed = owed(s, t, player, &[]);
    if s.each_token(picked).count() < owed.len() as u64 {
        s.ask(Pending::PayingPartsToBlock { picked, done });
        return Ok(());
    }
    debug_assert!(assigned(&owed, &listed(s, picked)).is_some());
    s.settle_question();
    sink.together();
    let paid = pay_with(s, t, sink, player, &owed, picked);
    sink.apart();
    paid?;
    layers::refresh(s, t, sink)?;
    if taps(&owed) && !block_cost::pay_owed(s, t, sink, player, done)? {
        return Ok(());
    }
    next_declaration(s, t, sink, done)
}

/// Goes on with the question once a player has left the game, the one paying if `payer_left`. What was
/// picked may have left with its owner, so the choice begins again.
pub(crate) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    payer_left: bool,
) -> Result<(), Full> {
    if payer_left {
        return block_team::settle_payer_left(s, t, sink, done, true);
    }
    if attacking(s).is_empty() {
        return next_declaration(s, t, sink, done);
    }
    if let Some(player) = declaring(s, done)
        && taps_first(s, t, sink, player, done)?
    {
        return Ok(());
    }
    pay_then_next(s, t, sink, done)
}
