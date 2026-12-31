//! Numbers that each player chooses in secret and that are then revealed
//! ([`vellum_card::ChoiceEffect::EachPlayerSecretlyChoosesNumber`],
//! [`vellum_card::ChoiceEffect::EachPlayerRevealsSecretNumber`] and
//! [`vellum_card::ChoiceEffect::SecretNumbersKept`]).
//!
//! Implements: none. The turn module owns the order of simultaneous choices (see CR 101.4).

use vellum_card::{ChosenKind, Objects, Players, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{ObjectRef, Zone};
use crate::zones;

/// "Each player secretly chooses a number. Then those numbers are revealed. Each player with the
/// highest number loses that much life." Zero through the highest life total of a player are
/// offered. The outcome is one if the ability's controller is among the players with the highest
/// number, and nothing otherwise.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // At least two numbers, so that everyone is asked.
    let most = highest_life(run).max(1);
    let chosen = choose_and_reveal(run, most)?;
    let highest = chosen.iter().map(|&(_, number)| number).max().unwrap_or(0);
    let lost = L::Life::try_from_i64(highest.into()).ok_or(Full::here())?;
    let mut yours = false;
    for (player, _) in chosen.into_iter().filter(|&(_, number)| number == highest) {
        yours |= player == you;
        life::lose(run.game(), player, lost)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(yours))?)
}

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers
/// simultaneously and determine the highest and lowest numbers revealed this way." The players
/// with each are kept for the rest of the effect ([`vellum_card::Players::WithNumber`]), and the
/// outcome counts the highest number.
///
/// Zero through one more than the highest life total of a player are offered, and at least
/// through [`LEAST_BOUND`]: a player may want a number above one that already costs its chooser
/// all of their life.
#[cold]
#[inline(never)]
pub(super) fn reveal<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let most = highest_life(run).saturating_add(1).max(LEAST_BOUND);
    let chosen = choose_and_reveal(run, most)?;
    let numbers = || chosen.iter().map(|&(_, number)| number);
    let highest = numbers().max().unwrap_or(0);
    let lowest = numbers().min().unwrap_or(0);
    let (mut with_highest, mut not_lowest) = (PlayerSet::NOBODY, PlayerSet::NOBODY);
    for &(player, number) in &chosen {
        if number == highest {
            with_highest.insert(player);
        }
        if number != lowest {
            not_lowest.insert(player);
        }
    }
    run.keep_number_ranks(with_highest, not_lowest);
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(highest))?)
}

/// "Each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose
/// an opponent with the highest number. [This] deals that much damage to them, then they may cast
/// a spell from among [those cards] without paying its mana cost. You put a card from among them
/// that wasn't cast this way into your hand."
///
/// Opponents choose in turn order from the active player (see CR 101.4), then all numbers are
/// revealed at once. If multiple opponents tie for the highest number, the controller chooses one
/// of them (see CR 608.2d). The exiled cards are tracked by [`ObjectRef`] so any card cast moves
/// to the stack as a new object (see CR 400.7) and is excluded from the uncast remainder.
#[cold]
#[inline(never)]
pub(super) fn opponents_bid_for_exiled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let exiled: Vec<ObjectRef<L>> =
        run.scene()
            .objects(among)
            .one_per_stack()
            .fold(Vec::new(), |mut list, slot| {
                list.push(run.state().object_ref(slot));
                list
            });
    let most = highest_life(run).saturating_add(1).max(LEAST_BOUND);
    let chosen = choose_and_reveal_for(run, Players::EachOpponent, 0, most)?;
    if chosen.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let highest = chosen.iter().map(|&(_, number)| number).max().unwrap_or(0);
    let mut tied = PlayerSet::NOBODY;
    for &(player, number) in &chosen {
        if number == highest {
            tied.insert(player);
        }
    }
    let winner = if let Some(sole) = tied.sole() {
        sole
    } else {
        let about: Bitboard<L::Slot> = exiled
            .iter()
            .copied()
            .filter(|&obj| run.state().is_current(obj))
            .map(|obj| obj.slot)
            .collect();
        let (game, resolution) = run.resolving();
        match choices::player(game, resolution, you, (ChosenKind::Opponent, tied), about)? {
            Some(ChosenValue::Player(seat)) => seat,
            _ => return Ok(Outcome::NOTHING),
        }
    };
    if highest > 0 {
        crate::combat::damage::to_players(run, PlayerSet::only(winner), L::Count::from(highest))?;
    }
    let available: Bitboard<L::Slot> = exiled
        .iter()
        .copied()
        .filter(|&obj| {
            run.state().is_current(obj) && run.state().object(obj.slot).zone() == Zone::Exile
        })
        .map(|obj| obj.slot)
        .collect();
    if !available.is_empty() {
        let (game, resolution) = run.resolving();
        crate::casting::start::offer_free(game, resolution, available, winner)?;
    }
    let remaining: Bitboard<L::Slot> = exiled
        .iter()
        .copied()
        .filter(|&obj| {
            run.state().is_current(obj) && run.state().object(obj.slot).zone() == Zone::Exile
        })
        .map(|obj| obj.slot)
        .collect();
    let moved = if remaining.is_empty() {
        Bitboard::EMPTY
    } else {
        let (game, resolution) = run.resolving();
        let card = choices::pick(
            game,
            resolution,
            you,
            remaining,
            Prompt::new(Purpose::Choose),
        )?;
        let single = Bitboard::single(card);
        zones::move_all_by(game, you, single, Zone::Hand, Reason::Effect)?;
        single
    };
    Ok(Outcome::of(moved, u32::from(highest))?)
}

/// "Each player hides at least one item, then all players reveal them simultaneously. Each player
/// loses life equal to the number of items they revealed. The player who revealed the fewest items
/// then loses half their life, rounded up. If two or more players are tied for fewest, each loses
/// half their life, rounded up."
///
/// Each of `players` chooses a number from `least` through the highest life total of a player, in
/// turn order from the active player (see [CR 101.4]: "Then the actions happen simultaneously."),
/// and at least two numbers are offered so that everyone is asked. The numbers are kept until the
/// effect is done. Every player loses their number before any life is halved, since the card says
/// "then" (see [CR 608.2c]: "The controller of the spell or ability follows its instructions in the
/// order written."). Half of a life total of 0 or less is 0 (see [CR 107.1b]). The outcome is
/// nothing.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[cold]
#[inline(never)]
pub(super) fn hidden_items<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    least: u16,
) -> Result<Outcome<L>, Stop> {
    let least = u8::try_from(least).unwrap_or(u8::MAX);
    let most = highest_life(run).max(i64::from(least) + 1);
    let chosen = choose_and_reveal_for(run, players, least, most)?;
    for &(player, number) in &chosen {
        let lost = L::Life::try_from_i64(number.into()).ok_or(Full::here())?;
        life::lose(run.game(), player, lost)?;
    }
    let fewest = chosen.iter().map(|&(_, number)| number).min();
    for (player, number) in chosen {
        if Some(number) != fewest {
            continue;
        }
        let life = run.state().player(player).life().to_i64().max(0);
        let half = L::Life::try_from_i64(life / 2 + life % 2).ok_or(Full::here())?;
        life::lose(run.game(), player, half)?;
    }
    Ok(Outcome::NOTHING)
}

/// The least that the highest number offered by [`reveal`] may be, however low the life totals.
const LEAST_BOUND: i64 = 20;

/// The highest life total of a player.
fn highest_life<L: Layout>(run: &Run<'_, '_, L>) -> i64 {
    (run.in_turn_order(Players::EachPlayer))
        .map(|player| run.state().player(player).life().to_i64())
        .fold(0, i64::max)
}

/// Each player chooses a number from zero through `most`, at most [`u8::MAX`], in turn order from
/// the active player. No event says what was chosen until the last of them has, and until then a
/// state dealt for another player has a number drawn at random in its place
/// ([`vellum_kernel::Capability::SecretNumbers`]). More than a `Small` decision can list moves the
/// game to `Large`.
fn choose_and_reveal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    most: i64,
) -> Result<Vec<(Seat, u8)>, Stop> {
    choose_and_reveal_for(run, Players::EachPlayer, 0, most)
}

/// As [`choose_and_reveal`], for `players` alone and numbers from `least`.
fn choose_and_reveal_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    least: u8,
    most: i64,
) -> Result<Vec<(Seat, u8)>, Stop> {
    let most = u8::try_from(most).unwrap_or(u8::MAX);
    let mut chosen = Vec::new();
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let numbers = (least..=most).map(L::Count::from);
        let prompt = Prompt::new(Purpose::ChooseNumber);
        let number = choices::number(game, resolution, player, numbers, prompt)?;
        chosen.push((player, number.to_u8_saturating()));
    }
    for &(player, number) in &chosen {
        let value = ChosenValue::Number(number);
        run.game().sink.note(Event::ValueChosen { player, value });
    }
    Ok(chosen)
}
