//! Replacement effects of how many cards a player mills, how much life a player gains or loses
//! and how a player's coins come up.
//!
//! Implements: none. Applies replacement effects to milling, life totals and flipping coins.

use vellum_card::{Ability, Players, Replaced, Replacement, Rewrite, Span};
use vellum_kernel::Number;

use crate::continuous::layers;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::state::Count;

/// The number of cards `player` mills where an instruction, a cost or dredge would have them
/// mill `n` ([`Replacement::mills_plus`]). Each effect applies once to each player an
/// instruction has mill (see [CR 614.5]): "A replacement effect doesn't invoke itself
/// repeatedly; it gets only one opportunity to affect an event". All of them add, so their
/// order changes nothing. Milling no cards is no event for one to replace (see [CR 614.7]): "If a
/// replacement effect would replace an event, but that event never happens, the replacement
/// effect simply doesn’t do anything." One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
/// [CR 614.7]: https://yawgatog.com/resources/magic-rules/#R6147
#[inline]
pub(crate) fn cards_milled<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: L::Count,
) -> Result<L::Count, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Mill) || n.is_zero() {
        return Ok(n);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Mill(players),
            rewrite: Rewrite::Plus(more),
        } => Some((players, more)),
        _ => None,
    };
    changed(game, player, ReplacementKind::Mill, pick, n, |n, more| {
        n.checked_add(more.into())
    })
}

/// The life `player` gains where something would have them gain `amount`
/// ([`Replacement::multiplies_life_gained`]). Each source that would have a player gain life
/// is an event of its own, damage dealt by a source with lifelink among them (see
/// [CR 119.10]): "Such abilities are treated as though they are written, “If a source would
/// cause [a player] to gain life, . . . .” If a player gains 0 life, no life gain event would
/// occur, and these effects won’t apply." All of them multiply, so their order changes nothing.
///
/// [CR 119.10]: https://yawgatog.com/resources/magic-rules/#R11910
#[inline]
pub(crate) fn life_gained<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Life,
) -> Result<L::Life, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::LifeGain) || amount <= L::Life::ZERO {
        return Ok(amount);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::Multiply(times),
        } => Some((players, times)),
        _ => None,
    };
    changed(
        game,
        player,
        ReplacementKind::LifeGain,
        pick,
        amount,
        |life, times| L::Life::try_from_i64(life.to_i64().checked_mul(times.into())?),
    )
}

/// The life `player` loses where something would have them lose `amount`
/// ([`Replacement::multiplies_life_lost`]): an effect, damage dealt to them, or a payment. Each
/// effect applies once to each loss (see [CR 614.5]): "A replacement effect doesn't invoke itself
/// repeatedly; it gets only one opportunity to affect an event". All of them multiply, so their
/// order changes nothing, and losing no life is no event for one to replace (see CR 614.7). The
/// caller has asked whether the player can lose life at all (see CR 119.8). One AND in a game
/// with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn life_lost<L: Layout, N: Number>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: N,
) -> Result<N, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::LifeLoss) || amount.is_zero() {
        return Ok(amount);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::LoseLife(players),
            rewrite: Rewrite::Multiply(times),
        } => Some((players, times)),
        _ => None,
    };
    changed(
        game,
        player,
        ReplacementKind::LifeLoss,
        pick,
        amount,
        |life, times| N::try_from_i64(life.to_i64().checked_mul(times.into())?),
    )
}

/// `n` as each replacement effect of `kind` that `pick` accepts changes it for `player`, by
/// the number the effect has.
#[cold]
#[inline(never)]
fn changed<L: Layout, N>(
    game: &mut Game<'_, L>,
    player: Seat,
    kind: ReplacementKind,
    pick: impl Fn(&Replacement) -> Option<(Players, u8)> + Copy,
    mut n: N,
    change: impl Fn(N, u8) -> Option<N>,
) -> Result<N, Full>
where
    N: Copy,
{
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| {
        pick(r)
            .filter(|(players, _)| is_for(players, player, s.controller(slot)))
            .map(|(_, by)| by)
    };
    for (_, _, ability, by) in super::replacements(s, game.table, kind, pick) {
        n = change(n, by).ok_or(Full::here())?;
        crate::coverage::hit(ability);
    }
    Ok(n)
}

/// Whether the coins `player` is about to flip for one instruction come up heads and win
/// ([`Replacement::wins_flips`]), noting that they flip. Whether this is "the first time you
/// flip one or more coins each turn" counts the instructions that had them flip this turn,
/// whoever controlled each and whether or not such a permanent was there. Two tests in a game
/// with no such card.
#[inline]
pub(crate) fn wins_flips<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<bool, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::CoinFlips) {
        return Ok(false);
    }
    flips_won(game, player)
}

/// [`wins_flips`] in a game with a card that says so.
#[cold]
#[inline(never)]
fn flips_won<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<bool, Full> {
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
            rewrite: Rewrite::WinFlips,
        } if (first || !first_each_turn) && is_for(&players, player, s.controller(slot)) => {
            Some(())
        }
        _ => None,
    };
    let mut won = false;
    for (_, _, ability, ()) in super::replacements(s, game.table, ReplacementKind::CoinFlips, pick)
    {
        won = true;
        crate::coverage::hit(ability);
    }
    Ok(won)
}
