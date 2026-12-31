//! What replacement effects say of a player's coins and dice.
//!
//! Implements: none. Applies replacement effects to coin flips and die rolls.

use vellum_card::{Ability, Replaced, Replacement, Rewrite, Span};
use vellum_kernel::Number;

use crate::continuous::layers;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::state::Count;
use crate::table::GameTable;

/// What replacement effects say of the coins a player flips for one instruction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Flips {
    /// Each coin comes up as it lands.
    Fair,
    /// The coins come up heads and win ([`Replacement::wins_flips`]).
    Won,
    /// This many coins are flipped in place of each, and all but one of them ignored
    /// ([`Replacement::flips_two_ignoring_one`]).
    OneOf(u32),
}

/// The most effects that double the coins whose coins are all flipped. A player who keeps one of
/// 1,024 coins has both results to choose from as surely as one with more.
const MOST_DOUBLINGS: u32 = 10;

/// What happens to the coins `player` is about to flip for one instruction ([`Flips`]), noting
/// that they flip. Whether this is "the first time you flip one or more coins each turn" counts
/// the instructions that had them flip this turn, whoever controlled each and whether or not such
/// a permanent was there. Where the flips are won, no coin's result matters, so none is flipped
/// twice (see CR 705.3). Two tests in a game with no such card.
#[inline]
pub(crate) fn flips<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Flips, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::CoinFlips) {
        return Ok(Flips::Fair);
    }
    replaced_flips(game, player)
}

/// [`flips`] in a game with a card that says something of them.
#[cold]
#[inline(never)]
fn replaced_flips<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Flips, Full> {
    let flipped = (game.state).counted(game.table, Count::CoinsFlipped, Span::ThisTurn, player);
    let first = flipped.is_zero();
    game.state.count(game.table, Count::CoinsFlipped, player)?;
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::CoinFlips {
                    players,
                    first_each_turn,
                },
            rewrite: rewrite @ (Rewrite::WinFlips | Rewrite::FlipTwoIgnoreOne),
        } if (first || !first_each_turn) && is_for(&players, player, s.controller(slot)) => {
            Some(matches!(rewrite, Rewrite::WinFlips))
        }
        _ => None,
    };
    let (mut won, mut doublings) = (false, 0);
    for (_, _, ability, wins) in
        super::replacements(s, game.table, ReplacementKind::CoinFlips, pick)
    {
        if wins {
            won = true;
        } else {
            doublings += 1;
        }
        crate::coverage::hit(ability);
    }
    Ok(match (won, doublings) {
        (true, _) => Flips::Won,
        (false, 0) => Flips::Fair,
        (false, n) => Flips::OneOf(1 << n.min(MOST_DOUBLINGS)),
    })
}

/// Whether the game has a card that asks a player something as dice are rolled: which roll to ignore
/// ([`Rewrite::ExtraDieChooseIgnored`]), or whether to change a result ([`Rewrite::AdjustDie`],
/// [`Rewrite::ExchangeDieWithBasePt`]) or to pay to roll dice again ([`Rewrite::PaidRerollOnce`]).
/// One AND.
#[inline]
pub(crate) fn may_choose(t: &GameTable) -> bool {
    t.replaces_any().replaces(ReplacementKind::DieChoice)
}

/// How many extra dice `player` rolls and ignores the lowest of when rolling a die
/// ([`Replacement::roll_die_advantage`], see CR 706.6). Each applicable replacement effect adds 1
/// (Barbarian Class, Pixie Guide). One AND in a game with no such card.
#[inline]
pub(crate) fn extra_dice_ignore_lowest<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<u8, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::RollDie) {
        return Ok(0);
    }
    extra_dice(game, player)
}

/// [`extra_dice_ignore_lowest`] in a game with a card that says so.
#[cold]
#[inline(never)]
fn extra_dice<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<u8, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraDieIgnoreLowest,
        } if is_for(&players, player, s.controller(slot)) => Some(()),
        _ => None,
    };
    let mut extra = 0_u8;
    for (_, _, ability, ()) in super::replacements(s, game.table, ReplacementKind::RollDie, pick) {
        extra = extra.saturating_add(1);
        crate::coverage::hit(ability);
    }
    Ok(extra)
}
