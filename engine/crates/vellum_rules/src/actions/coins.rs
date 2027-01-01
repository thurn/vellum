//! Flipping a coin for a win-or-lose result, or for the face it lands on.
//!
//! Implements: CR 705.2, CR 705.3
//!
//! Every instruction that flips coins ends by raising [`vellum_card::Act::Randomizes`] once for each
//! player who flipped one or more ([`flipped`]).

use vellum_card::{Amount, ChosenKind, CoinFlips, Effect, Objects, Players, Prompt, Purpose};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::chance;
use crate::combat::damage;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, named};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Event;
use crate::replacement::{self, Flips};
use crate::state::ObjectRef;
use crate::zones::tokens::stack::apart;

/// A coin that has landed, or the several flipped in its place ([`Flips::OneOf`]).
#[derive(Clone, Copy)]
enum Landed {
    /// It came up so: won, or heads where nobody wins or loses the flip.
    As(bool),
    /// The coins came up both ways, and the player has yet to ignore all but one.
    Either,
}

/// `player` flips a coin, as `flips` says of it. A fair coin against any call is a fair win, so one
/// draw from the game's randomness decides it (architecture §14), or while a save replays, its
/// record ([`chance`]). Where an effect says that they win it, no coin is thrown ([CR 705.3]): "An
/// effect may state that a coin flip has a certain result and/or that a certain player wins a coin
/// flip. In that case, ignore the actual results of that flip and use the indicated results
/// instead."
///
/// [CR 705.3]: https://yawgatog.com/resources/magic-rules/#R7053
fn throw<L: Layout>(game: &mut Game<'_, L>, player: Seat, flips: Flips) -> Result<Landed, Full> {
    Ok(match flips {
        Flips::Won => Landed::As(true),
        Flips::Fair => Landed::As(chance::flip(game.state, game.sink, player)?),
        Flips::OneOf(coins) => match chance::flip_several(game.state, game.sink, player, coins)? {
            Some(all) => Landed::As(all),
            None => Landed::Either,
        },
    })
}

/// Whether the coin came up as a win, or as heads with `faces_only`, once `player` has ignored the
/// others flipped in its place. They choose when every coin of the instruction has landed, by a
/// ruling on "If you would flip a coin, instead flip two coins and ignore one": "You will know the
/// results of all simultaneous flips before choosing which to ignore." The question is about the
/// permanent the coin is flipped for, if it is for one.
fn keep<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    landed: Landed,
    faces_only: bool,
    about: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    match landed {
        Landed::As(won) => Ok(won),
        Landed::Either => keep_either(game, player, faces_only, about),
    }
}

/// The coins of one instruction in the order they are told: those with nothing to choose first, so
/// that a player sees every result that is certain before they ignore a coin.
fn certain_first<T>(coins: Vec<(T, Landed)>) -> impl Iterator<Item = (T, Landed)> {
    let (certain, open): (Vec<_>, Vec<_>) =
        (coins.into_iter()).partition(|(_, landed)| matches!(landed, Landed::As(_)));
    certain.into_iter().chain(open)
}

/// Asks `player` which of two results to keep ([`Purpose::KeepFlip`]).
#[cold]
#[inline(never)]
fn keep_either<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    faces_only: bool,
    about: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::KeepFlip).most(u16::from(faces_only));
    let d = Decision::options(player, DecisionKind::YesNo, options, prompt).about(about);
    let answered = replacement::answer(game.state, game.sink, &d)?;
    Ok(d.candidates.option(answered) == Some(Opt::Yes))
}

/// `player` won or lost a flip for an effect of `source`
/// ([CR 705.2](https://yawgatog.com/resources/magic-rules/#R7052)): "the player that flips
/// the coin calls 'heads' or 'tails.' If the call matches the result, the player wins the
/// flip."
fn settle<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: ObjectRef<L>,
    won: bool,
) -> Result<(), Full> {
    game.settle(Event::CoinFlip {
        player,
        won,
        source,
    })
}

/// Shows the face of a coin `player` flipped for an effect of `source`, where nobody wins or loses
/// the flip (see CR 705.2), so that nothing triggers on it. `about` is the permanent the coin was
/// flipped for, when the effect flips one for each of several.
fn show_face<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: ObjectRef<L>,
    heads: bool,
    about: Option<ObjectRef<L>>,
) {
    game.sink.note(Event::CoinFace {
        player,
        heads,
        source,
        about,
    });
}

/// `player` has flipped one or more coins at one time, whether or not anyone wins or loses them, and
/// each has been settled ([`crate::stack::trigger::randomized`]).
#[inline]
fn flipped<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<(), Full> {
    crate::stack::trigger::randomized(game.state, game.table, player)
}

/// `player` flips one coin by itself for an effect of `source`. Returns whether they won the flip.
pub fn flip<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: ObjectRef<L>,
) -> Result<bool, Full> {
    let flips = replacement::flips(game, player)?;
    let landed = throw(game, player, flips)?;
    let won = keep(game, player, landed, false, Bitboard::EMPTY)?;
    settle(game, player, source, won)?;
    flipped(game, player)?;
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
    let flips = replacement::flips(game, player)?;
    let landed = throw(game, player, flips)?;
    let heads = keep(game, player, landed, true, Bitboard::EMPTY)?;
    show_face(game, player, source, heads, None);
    flipped(game, player)?;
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
    // Every player's coins land before anyone ignores one.
    let mut landed = Vec::new();
    for player in run.in_turn_order(players) {
        let game = run.game();
        let flips = replacement::flips(game, player)?;
        landed.push((player, throw(game, player, flips)?));
    }
    let mut won = 0;
    for (player, landed) in certain_first(landed) {
        let game = run.game();
        let kept = keep(game, player, landed, false, Bitboard::EMPTY)?;
        settle(game, player, source, kept)?;
        flipped(game, player)?;
        won += u32::from(kept);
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
    let game = run.game();
    let said = replacement::flips(game, player)?;
    let landed: Vec<((), Landed)> = (0..coins)
        .map(|_| Ok(((), throw(game, player, said)?)))
        .collect::<Result<_, Full>>()?;
    let mut won = 0;
    for ((), landed) in certain_first(landed) {
        let kept = keep(game, player, landed, flips.faces_only, Bitboard::EMPTY)?;
        // CR 705.2: "No player wins or loses a coin flip for this kind of effect."
        // Record the face for display without settling a win or loss.
        if flips.faces_only {
            show_face(game, player, source, kept, None);
        } else {
            settle(game, player, source, kept)?;
        }
        won += u32::from(kept);
    }
    if coins > 0 {
        flipped(game, player)?;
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
        if !flip(run.game(), player, source)? {
            break;
        }
        won += 1;
    }
    Outcome::of(Bitboard::EMPTY, won)
}

/// The most flips of [`flip_until_loss_or_stop`]: more than any reward asks for, and few enough
/// that the answers fit the resolution's record.
const MOST_FLIPS: u16 = 12;

/// [`ChoiceEffect::FlipUntilLossOrStop`](vellum_card::ChoiceEffect::FlipUntilLossOrStop): the
/// controller flips (see CR 705.2) until they lose a flip or choose to stop, which they are asked
/// after each flip won. After a loss nothing is done. Otherwise each reward is carried out whose
/// place is at most the flips won. The outcome is the flips won, and nothing after a loss.
#[cold]
#[inline(never)]
pub(crate) fn flip_until_loss_or_stop<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rewards: [&'static Effect; 3],
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut won = 0;
    loop {
        if !flip(run.game(), player, source)? {
            return Ok(Outcome::NOTHING);
        }
        won += 1;
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::FlipAgain)
            .most(won)
            .count(u16::try_from(rewards.len()).unwrap_or(u16::MAX));
        if won == MOST_FLIPS
            || !crate::interpret::choices::yes_no(
                game,
                resolution,
                player,
                prompt,
                Bitboard::EMPTY,
            )?
        {
            break;
        }
    }
    let outcome = Outcome::of(Bitboard::EMPTY, u32::from(won))?;
    for reward in rewards.into_iter().take(usize::from(won)) {
        run.carry_out_after(outcome, reward)?;
    }
    Ok(outcome)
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
    let left = run.permanents(among);
    if left.slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // All these coins are flipped at once.
    let flips = replacement::flips(run.game(), player)?;
    let mut landed = Vec::new();
    let game = run.game();
    let tokens = apart(game.state, game.sink, left.slots(), u64::MAX)?;
    let mut tokens = game.state.permanents_in(tokens);
    while let Some(permanent) = run.state().next_permanent(&mut tokens) {
        landed.push((permanent.slot(), throw(run.game(), player, flips)?));
    }
    let mut tails = Bitboard::EMPTY;
    for (one, landed) in certain_first(landed) {
        let game = run.game();
        let heads = keep(game, player, landed, true, Bitboard::single(one))?;
        let about = game.state.object_ref(one);
        show_face(game, player, source, heads, Some(about));
        if !heads {
            tails.insert(one);
        }
    }
    flipped(run.game(), player)?;
    Ok(Outcome::acted_on(run.state(), tails))
}

/// [`ChoiceEffect::FlipCoinEachPlayer`](vellum_card::ChoiceEffect::FlipCoinEachPlayer): each
/// of `players` flips a coin of their own, all of them before anything is done about any. Only
/// the face matters, so no player wins or loses a flip (see CR 705.2) and nothing triggers on
/// one. Those whose coin came up tails are kept for the rest of the effect.
#[cold]
#[inline(never)]
pub(crate) fn flip_each_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut landed = Vec::new();
    for player in run.in_turn_order(players) {
        let game = run.game();
        let flips = replacement::flips(game, player)?;
        landed.push((player, throw(game, player, flips)?));
    }
    let mut tails = PlayerSet::NOBODY;
    for (player, landed) in certain_first(landed) {
        let game = run.game();
        let heads = keep(game, player, landed, true, Bitboard::EMPTY)?;
        show_face(game, player, source, heads, None);
        if !heads {
            tails.insert(player);
        }
        flipped(game, player)?;
    }
    run.keep_unpaid(tails);
    Outcome::of(Bitboard::EMPTY, tails.count())
}

/// [`ChoiceEffect::FlipForOpponents`](vellum_card::ChoiceEffect::FlipForOpponents): the
/// controller flips a coin for each of their opponents, in turn order, all of them before anything
/// is done about any, since (see [CR 608.2c]) "The controller of the spell or ability follows its
/// instructions in the order written." Each is won or lost (see [CR 705.2]): "If the call matches
/// the result, the player wins the flip." Then `won` runs
/// with the number won, and `lost` with the opponents whose flips were lost kept as
/// [`Players::Unpaid`]. The outcome is the flips won.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
#[cold]
#[inline(never)]
pub(crate) fn flip_for_opponents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    won: &'static Effect,
    lost: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let flips = replacement::flips(run.game(), player)?;
    let mut landed = Vec::new();
    for opponent in run.in_turn_order(Players::EachOpponent) {
        landed.push((opponent, throw(run.game(), player, flips)?));
    }
    if landed.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut wins = 0;
    let mut losers = PlayerSet::NOBODY;
    for (opponent, landed) in certain_first(landed) {
        let game = run.game();
        let kept = keep(game, player, landed, false, Bitboard::EMPTY)?;
        settle(game, player, source, kept)?;
        if kept {
            wins += 1;
        } else {
            losers.insert(opponent);
        }
    }
    flipped(run.game(), player)?;
    run.keep_unpaid(losers);
    let outcome = Outcome::of(Bitboard::EMPTY, wins)?;
    if wins > 0 {
        run.carry_out_after(outcome, won)?;
    }
    if losers.count() > 0 {
        run.carry_out_after(outcome, lost)?;
    }
    Ok(outcome)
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
    let game = run.game();
    let flips = replacement::flips(game, player)?;
    let landed = vec![
        ((), throw(game, player, flips)?),
        ((), throw(game, player, flips)?),
    ];
    let mut heads = 0;
    for ((), landed) in certain_first(landed) {
        let came_up = keep(game, player, landed, true, Bitboard::EMPTY)?;
        show_face(game, player, source, came_up, None);
        heads += u32::from(came_up);
    }
    flipped(game, player)?;
    let outcome = Outcome::of(Bitboard::EMPTY, heads)?;
    match heads {
        2 => run.carry_out_after(outcome, both_heads)?,
        0 => run.carry_out_after(outcome, both_tails)?,
        _ => {}
    }
    Ok(outcome)
}
