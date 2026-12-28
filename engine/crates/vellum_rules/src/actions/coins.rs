//! Flipping a coin for a win-or-lose result.
//!
//! Implements: CR 705.2, CR 705.3

use vellum_card::{Amount, ChosenKind, CoinFlips, Effect, Objects, Players};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::chance;
use crate::combat::damage;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, named};
use crate::layout::Layout;
use crate::replacement::event::Event;
use crate::state::ObjectRef;
use crate::zones::tokens::stack::split_one;

/// `player` flips a coin for an effect of `source`. Returns whether they won the flip
/// ([CR 705.2](https://yawgatog.com/resources/magic-rules/#R7052)): "the player that flips
/// the coin calls 'heads' or 'tails.' If the call matches the result, the player wins the
/// flip." A fair coin against any call is a fair win, so one draw from the game's
/// randomness decides it (architecture §14), or while a save replays, its record
/// ([`chance`]). With `wins`, an effect says that they win it, and no coin is thrown
/// ([CR 705.3]): "An effect may state that a coin flip has a certain result and/or that a
/// certain player wins a coin flip. In that case, ignore the actual results of that flip and
/// use the indicated results instead."
///
/// [CR 705.3]: https://yawgatog.com/resources/magic-rules/#R7053
pub fn flip<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: ObjectRef<L>,
    wins: bool,
) -> Result<bool, Full> {
    let won = wins || chance::flip(game.state, game.sink, player)?;
    game.settle(Event::CoinFlip {
        player,
        won,
        source,
    })?;
    Ok(won)
}

/// `player` flips a coin for `source`, of which only the face matters (CR 705.2): "No player wins or
/// loses a coin flip for this kind of effect." So nothing triggers on it, and it is only shown.
/// Returns whether it came up heads, which it does if an effect says so of the player's coins
/// (CR 705.3).
#[cold]
#[inline(never)]
pub(crate) fn flip_face<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: ObjectRef<L>,
) -> Result<bool, Full> {
    let heads = crate::replacement::wins_flips(game, player)?
        || chance::flip(game.state, game.sink, player)?;
    game.sink.note(Event::CoinFlip {
        player,
        won: heads,
        source,
    });
    Ok(heads)
}

/// [`Effect::FlipCoin`](vellum_card::Effect::FlipCoin): "[Player] flips a coin" (CR 705.2),
/// for the source of what is resolving. The outcome is the flips won, so it did something
/// when the player won theirs
/// ([`Condition::WonFlip`](vellum_card::Condition::WonFlip)).
///
/// An ability with no source, such as an emblem's, does nothing here
/// ([`Resolution::needed_source`](crate::resolution::Resolution::needed_source)).
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut won = 0;
    for player in run.in_turn_order(players) {
        // Read once for all the coins the instruction has this player flip: "the first time you
        // flip one or more coins each turn, those coins come up heads".
        let wins = crate::replacement::wins_flips(run.game(), player)?;
        won += u32::from(flip(run.game(), player, source, wins)?);
    }
    Outcome::of(Bitboard::EMPTY, won)
}

/// "Choose a number between [min] and [max]. Flip that many coins", then what is done for each
/// flip won and each flip lost ([`CoinFlips`]), or "flip [n] coins", which asks nobody. The controller chooses the number as the
/// instruction is reached (see CR 608.2d) and flips the coins one after another, each of them won
/// or lost on its own ([CR 705.2]) and each a win for "whenever you win a coin flip". Only then is
/// anything done about them, once for the flips won and once for those lost. The outcome is the
/// flips won.
///
/// As for [`instruction`], an ability with no source does nothing here, and what makes "the first
/// time you flip one or more coins each turn" a win is read once for all the coins.
///
/// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
pub(crate) fn flip_chosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
    flips: &'static CoinFlips,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let coins = if let Some(coins) = flips.fixed() {
        u32::from(coins)
    } else {
        let CoinFlips { min, max, .. } = *flips;
        named::instruction(run, Players::You, ChosenKind::Number { min, max }, None)?;
        u32::from(run.scene().byte_amount(Amount::ChosenNumber)?)
    };
    let wins = crate::replacement::wins_flips(run.game(), player)?;
    let mut won = 0;
    for _ in 0..coins {
        // CR 705.2: "No player wins or loses a coin flip for this kind of effect."
        // Record the face for display without settling a win or loss.
        let counted = if flips.faces_only {
            let game = run.game();
            let heads = wins || chance::flip(game.state, game.sink, player)?;
            game.sink.note(Event::CoinFlip {
                player,
                won: heads,
                source,
            });
            heads
        } else {
            flip(run.game(), player, source, wins)?
        };
        won += u32::from(counted);
    }
    for (n, effect) in [(won, flips.per_win), (coins - won, flips.per_lose)] {
        if n > 0 {
            run.carry_out_after(Outcome::of(Bitboard::EMPTY, n)?, effect)?;
        }
    }
    let outcome = Outcome::of(Bitboard::EMPTY, won)?;
    if let Some((all, effect)) = flips.if_all_won
        && won == u32::from(all)
    {
        run.carry_out_after(outcome, effect)?;
    }
    Ok(outcome)
}

/// The most flips "until you lose a flip" wins. Only an effect that wins every flip for good
/// could reach it, and no fair coin does.
const MOST_WINS_IN_A_ROW: u32 = 100;

/// [`ChoiceEffect::FlipUntilLoss`](vellum_card::ChoiceEffect::FlipUntilLoss): the controller
/// flips one coin after another until they lose one (see CR 705.2). Each flip is its own, so
/// "the first time you flip one or more coins each turn" wins only the first. The outcome is the
/// flips won.
#[cold]
#[inline(never)]
pub(crate) fn flip_until_loss<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut won = 0;
    while won < MOST_WINS_IN_A_ROW {
        let wins = crate::replacement::wins_flips(run.game(), player)?;
        if !flip(run.game(), player, source, wins)? {
            break;
        }
        won += 1;
    }
    Outcome::of(Bitboard::EMPTY, won)
}

/// [`ChoiceEffect::FlipCoinForEach`](vellum_card::ChoiceEffect::FlipCoinForEach): a coin for
/// each permanent of `among`, each token of a stack apart. Only heads or tails matters, so no
/// player wins or loses a flip (see CR 705.2) and nothing triggers on one: the flips are only
/// shown. The outcome is the permanents whose coin came up tails.
#[cold]
#[inline(never)]
pub(crate) fn flip_for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut left = run.permanents(among);
    if left.slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // All these coins are flipped at once.
    let heads_for_sure = crate::replacement::wins_flips(run.game(), player)?;
    let mut tails = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let slot = permanent.slot();
        for _ in 0..run.state().multiplicity(slot) {
            let game = run.game();
            let one = split_one(game.state, game.sink, slot)?;
            let won = heads_for_sure || chance::flip(game.state, game.sink, player)?;
            game.sink.note(Event::CoinFlip {
                player,
                won,
                source,
            });
            if !won {
                tails.insert(one);
            }
        }
    }
    Ok(Outcome::acted_on(run.state(), tails))
}

/// The most passes [`flip_until_all_heads`] makes. Only an effect that keeps one player's coins
/// from coming up heads could reach it, and no fair coins do.
const MOST_PASSES: u32 = 100;

/// [`ChoiceEffect::FlipUntilAllHeads`](vellum_card::ChoiceEffect::FlipUntilAllHeads): the
/// controller and each of `with` flip a coin, and `damage` damage is dealt at the same time to
/// each player whose coin came up tails, until all the coins of one pass come up heads. Only the
/// face matters, so nobody wins or loses a flip (see [CR 705.2]) and nothing triggers on one. A
/// player at 0 life loses only once the spell has resolved. The outcome is the passes that dealt
/// damage.
///
/// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
#[cold]
#[inline(never)]
pub(crate) fn flip_until_all_heads<L: Layout>(
    run: &mut Run<'_, '_, L>,
    with: Players,
    damage: u8,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(you) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut flippers = vec![you];
    flippers.extend(run.in_turn_order(with).filter(|&player| player != you));
    let mut passes = 0;
    while passes < MOST_PASSES {
        let mut tails = PlayerSet::NOBODY;
        for &player in &flippers {
            if !flip_face(run.game(), player, source)? {
                tails = tails.union(PlayerSet::only(player));
            }
        }
        if tails.is_empty() {
            break;
        }
        passes += 1;
        let lost = run.sum_life_lost();
        damage::to_players(run, tails, L::Count::from(damage))?;
        run.match_life_lost(lost)?;
    }
    Outcome::of(Bitboard::EMPTY, passes)
}

/// [`ChoiceEffect::FlipPair`](vellum_card::ChoiceEffect::FlipPair): two coins, then what is done
/// if both came up heads or both tails. Only the face matters, so no player wins or loses a flip
/// (see [CR 705.2]) and nothing triggers on one: the flips are only shown. An effect that has the
/// player's coins come up heads does so here too
/// ([CR 705.3](https://yawgatog.com/resources/magic-rules/#R7053)). The outcome is the heads.
///
/// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
#[cold]
#[inline(never)]
pub(crate) fn flip_pair<L: Layout>(
    run: &mut Run<'_, '_, L>,
    both_heads: &'static Effect,
    both_tails: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let heads_for_sure = crate::replacement::wins_flips(run.game(), player)?;
    let mut heads = 0;
    for _ in 0..2 {
        let game = run.game();
        let won = heads_for_sure || chance::flip(game.state, game.sink, player)?;
        game.sink.note(Event::CoinFlip {
            player,
            won,
            source,
        });
        heads += u32::from(won);
    }
    let outcome = Outcome::of(Bitboard::EMPTY, heads)?;
    match heads {
        2 => run.carry_out_after(outcome, both_heads)?,
        0 => run.carry_out_after(outcome, both_tails)?,
        _ => {}
    }
    Ok(outcome)
}
