//! Proliferate ([CR 701.34a]): choosing permanents and players that have counters, then giving
//! each one more counter of each kind it has.
//!
//! [CR 701.34a]: https://yawgatog.com/resources/magic-rules/#R70134a
//!
//! Implements: CR 701.34a, CR 701.34b

use vellum_card::Recipients;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Act, Prompt, Purpose, Stop};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement;
use crate::replacement::event::{CounterAction, EventKind};
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::CounterKind;

use super::counters;

/// The most kinds of counter one permanent or player is given at once in `Small`; one more
/// makes the game continue in `Large`.
const KINDS: usize = 8;

/// [`Effect::Proliferate`](vellum_card::Effect::Proliferate) ([CR 701.34a]): "To proliferate
/// means to choose any number of permanents and/or players that have a counter, then give each
/// one additional counter of each kind that permanent or player already has."
///
/// The controller of what resolves picks one candidate at a time ([`Purpose::Proliferate`]),
/// each pick leaving the list, until they end the choice; with no candidate nothing is asked.
/// Then each chosen permanent gets its counters, in battlefield order, by an effect (so the
/// replacement effects of counters apply), and then each chosen player, in seat order. The
/// outcome is the permanents that had a counter put on them, "permanents that had a counter put on
/// them this way". A permanent chosen that got none is not among them, because it can't have
/// counters put on it or a replacement effect put none.
///
/// Where a replacement effect has them proliferate twice instead
/// ([`replacement::times_proliferating`]), the whole is done again, with choices of its own, and
/// the outcome is what got a counter either time.
///
/// [CR 701.34a]: https://yawgatog.com/resources/magic-rules/#R70134a
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let times = replacement::times_proliferating(run.game(), player)?.to_u64();
    let mut given = Bitboard::EMPTY;
    for _ in 0..times {
        given |= once(run)?;
    }
    Ok(Outcome::acted_on(run.state(), given))
}

/// [`CounterChoice::AddEachCounterKind`](vellum_card::CounterChoice::AddEachCounterKind): gives
/// one additional counter of each kind that the permanents and players named by `to` already have
/// (see CR 122.1), without choosing kinds or raising a proliferate event. A target with no counters
/// is legal (see CR 115.1d) and gets none; an illegal target gets none (see CR 608.2b).
/// Replacements apply once per kind, and a player's counters of several kinds are put at once
/// (see CR 603.6c).
#[cold]
#[inline(never)]
pub(crate) fn add_each_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
) -> Result<Outcome<L>, Full> {
    let (permanents, players) = match to {
        Recipients::Players(players) => (Bitboard::EMPTY, run.scene().players(players)),
        Recipients::Permanents(objects) => (run.permanents(objects).slots(), PlayerSet::NOBODY),
        Recipients::Both(players, objects) => (
            run.permanents(objects).slots(),
            run.scene().players(players),
        ),
        Recipients::PlayersWho(..)
        | Recipients::AttackedBy(_)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => return Ok(Outcome::NOTHING),
    };
    if permanents.is_empty() && players.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let by = run.you();
    let game = run.game();
    give_permanents(game, permanents, by)?;
    if !players.is_empty() {
        counters::at_once::begin(game.table, game.sink);
        let given = give_players(game, players, by, false);
        counters::at_once::finish(game, given)?;
    }
    Ok(Outcome::acted_on(run.state(), permanents))
}

/// Proliferates one time, and returns the permanents that got a counter. Then the abilities that trigger on
/// proliferating do ([`Act::Proliferates`]), also when nothing was chosen, since "any number"
/// (see CR 701.34a) may be none.
fn once<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Bitboard<L::Slot>, Stop> {
    let (game, resolution) = run.resolving();
    let (permanents, players) = choose(game, resolution)?;
    let by = resolution.controller();
    // CR 701.34a gives "each one additional counter of each kind" in one event.
    // Group only this choice so a second proliferation has its own counter changes.
    game.sink.together();
    let given = give_permanents(game, permanents, by).and_then(|given| {
        counters::at_once::begin(game.table, game.sink);
        let players_given = give_players(game, players, by, true);
        counters::at_once::finish(game, players_given).map(|()| given)
    });
    game.sink.apart();
    let given = given?;
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        trigger::player_acted(game.state, game.table, by, Act::Proliferates)?;
    }
    Ok(given)
}

/// Has `by` give each permanent in `permanents`, in battlefield order, one more counter of each
/// kind it already has. The kinds are read once per permanent before placing any, so a
/// replacement effect that adds another kind does not count as already present. Returns the
/// permanents that have more counters than before.
fn give_permanents<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Bitboard<L::Slot>,
    by: Seat,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut given = Bitboard::EMPTY;
    let mut left = game.state.permanents_in(permanents);
    let by = counters::Putter::effect(by);
    // One proliferation puts all its counters at once.
    let mut together = counters::listened(game.table).then(|| counters::Together::new(by));
    while let Some(object) = game.state.next_permanent(&mut left) {
        // The kinds it has as it is given them: a replacement effect on an earlier kind
        // may have added another, which "already has" does not count.
        let kinds = kinds::<L>(
            game.state
                .counters(object.slot())
                .iter()
                .map(|(kind, _)| kind),
        )?;
        let before = game.state.counters(object.slot()).total();
        for &kind in kinds.as_slice() {
            let kind = CounterKind::ALL[usize::from(kind)];
            match &mut together {
                Some(together) => {
                    together.add(game, object, kind, L::Count::ONE, CounterAction::Plain)?;
                }
                None => counters::add(game, object, kind, L::Count::ONE, by)?,
            }
        }
        if game.state.counters(object.slot()).total() > before {
            given.insert(object.slot());
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(given)
}

/// Has `by` give each of `players`, in seat order, one more counter of each kind they have.
/// With `proliferating`, one player of each team that shares its poison counters gets a poison
/// counter ([CR 701.34b]): "If more than one player on a team is chosen this way, only one of those
/// players can be given an additional poison counter." The rule lets the player who proliferates
/// choose which, and here it is the first of them in seat order: who chose may leave out the others.
///
/// [CR 701.34b]: https://yawgatog.com/resources/magic-rules/#R70134b
fn give_players<L: Layout>(
    game: &mut Game<'_, L>,
    players: PlayerSet,
    by: Seat,
    proliferating: bool,
) -> Result<(), Full> {
    let mut poisoned = PlayerSet::NOBODY;
    for player in players.in_seat_order() {
        let kinds = kinds::<L>(game.state.player_counters(player).map(|(kind, _)| kind))?;
        for &kind in kinds.as_slice() {
            let kind = CounterKind::ALL[usize::from(kind)];
            if proliferating && kind == CounterKind::Poison {
                if poisoned.contains(player) {
                    continue;
                }
                poisoned = poisoned.union(game.state.sharing_totals(player));
            }
            counters::give_player_counters(game, player, by, kind, L::Count::ONE)?;
        }
    }
    Ok(())
}

/// The kinds of counter of `of`, kept apart from the state that holds them, each as its
/// place in [`CounterKind::ALL`].
fn kinds<L: Layout>(of: impl Iterator<Item = CounterKind>) -> Result<L::Queue<u8, KINDS>, Full> {
    let mut kinds: L::Queue<u8, KINDS> = Default::default();
    for kind in of {
        kinds.push(kind as u8)?;
    }
    Ok(kinds)
}

/// Asks the controller for the permanents and players to proliferate onto, one pick at a
/// time: the end first, then each player with a counter in seat order, then each permanent
/// with a counter, interchangeable ones as one option (§7.2).
fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
) -> Result<(Bitboard<L::Slot>, PlayerSet), Stop> {
    let controller = resolution.controller();
    let candidates = game
        .state
        .permanents()
        .slots()
        .filter(|slot| game.state.counters(slot).iter().next().is_some());
    let players = game
        .state
        .players()
        .filter(|player| game.state.player_counters(player).next().is_some());
    let (mut chosen, mut chosen_players) = (Bitboard::EMPTY, PlayerSet::NOBODY);
    loop {
        let unchosen = players.filter(|player| !chosen_players.contains(player));
        let list = options(game, unchosen, candidates & !chosen)?;
        if list.len() == 1 {
            break;
        }
        let prompt = Prompt::new(Purpose::Proliferate);
        let d = Decision::options(controller, DecisionKind::ChooseUpTo, list, prompt);
        let answer = resolution.answer(game, &d)?;
        match d.candidates.option(answer) {
            Some(Opt::Player(player)) => chosen_players.insert(player),
            Some(Opt::Object(slot)) => {
                chosen.insert(crate::zones::tokens::stack::split_one(
                    game.state, game.sink, slot,
                )?);
            }
            _ => break,
        }
    }
    Ok((chosen, chosen_players))
}

/// The options of one pick: the end, then `players` by seat, then `permanents`.
pub(super) fn options<L: Layout>(
    game: &Game<'_, L>,
    players: PlayerSet,
    permanents: Bitboard<L::Slot>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    list.push(Opt::Done)?;
    for player in players.in_seat_order() {
        list.push(Opt::Player(player))?;
    }
    let left = crate::engine::collapse(game.state, permanents);
    Candidates::<L>::extend_options(&mut list, left, |out, slot| out.push(Opt::Object(slot)))?;
    Ok(list)
}
