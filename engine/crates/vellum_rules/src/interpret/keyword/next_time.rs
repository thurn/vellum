//! Effects that wait for the next time something happens ([`NextTime`]).

use vellum_card::Players;
use vellum_card::effect::NextTime;

use crate::bitboard::Bitboard;
use crate::continuous::start;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, TurnStep};
use vellum_kernel::effects::{OneTime, Skip};

/// Starts the effect `next` says on each player or permanent it names. A skipped untap step lasts
/// until such a step comes (see [CR 614.10a]): "Anything scheduled for the “next” occurrence of
/// something waits for the first occurrence that isn’t skipped." Adapting as though with no +1/+1
/// counters ends with the turn ([`crate::actions::adapt`]). Permanents kept tapped are read as
/// the player's untap step comes: by type, the effect is on the player, and by name, on each
/// permanent. The outcome is how many players it is on, or the permanents.
///
/// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    next: NextTime,
) -> Result<Outcome<L>, Full> {
    match next {
        NextTime::SkipUntapStep(players) => {
            let step = Skip::Step(TurnStep::Untap);
            skip(run, players, step, Duration::Indefinite)
        }
        NextTime::SkipDrawStep(players) => {
            let step = Skip::Step(TurnStep::Draw);
            skip(run, players, step, Duration::Indefinite)
        }
        NextTime::SkipPhase(players, phase) => {
            skip(run, players, Skip::Phase(phase), Duration::Indefinite)
        }
        // See CR 614.10a: with no such phase left in the turn, the skip ends unused.
        NextTime::SkipPhaseThisTurn(players, phase) => {
            skip(run, players, Skip::Phase(phase), Duration::EndOfTurn)
        }
        NextTime::SkipTurn(players) => skip(run, players, Skip::Turn, Duration::Indefinite),
        NextTime::KeepTapped(players, types) | NextTime::KeepAllTapped(players, types) => {
            let named = run.scene().players(players);
            let (game, resolution) = run.resolving();
            let mut count = 0;
            for player in game.state.players_in_turn_order(named) {
                let everyones = matches!(next, NextTime::KeepAllTapped(..));
                let keep = Continuous::KeepTapped(player, types, everyones);
                start(game, resolution, keep, Duration::Indefinite)?;
                count += 1;
            }
            Outcome::of(Bitboard::EMPTY, count)
        }
        NextTime::TapAndSkipUntapOf { objects, player } => {
            // The set is fixed before anything is tapped, and includes permanents tapped
            // already (see CR 608.2c).
            let mut left = run.permanents(objects);
            let named = run.scene().players(player);
            let outcome = crate::actions::tap::instruction(run, objects)?;
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let (game, resolution) = run.resolving();
                for player in game.state.players_in_turn_order(named) {
                    let keep = Continuous::NextTimeOf(permanent, OneTime::SkipUntapOf(player));
                    start(game, resolution, keep, Duration::Indefinite)?;
                }
            }
            Ok(outcome)
        }
        NextTime::SkipUntaps { objects, steps } => {
            crate::actions::tap::skip_next_untap_instruction(run, objects, steps)
        }
        NextTime::SkipUntapOf { objects, player } => {
            let mut left = run.permanents(objects);
            let named = run.scene().players(player);
            let mut marked = Bitboard::EMPTY;
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let (game, resolution) = run.resolving();
                for player in game.state.players_in_turn_order(named) {
                    let keep = Continuous::NextTimeOf(permanent, OneTime::SkipUntapOf(player));
                    start(game, resolution, keep, Duration::Indefinite)?;
                }
                marked.insert(permanent.slot());
            }
            Ok(Outcome::acted_on(run.state(), marked))
        }
        NextTime::LoseGame { instead } => crate::sba::losses::next_instruction(run, instead),
        NextTime::AdaptAsBare(objects) => {
            let mut left = run.permanents(objects);
            let mut named = Bitboard::EMPTY;
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let (game, resolution) = run.resolving();
                let bare = Continuous::NextTimeOf(permanent, OneTime::AdaptAsBare);
                start(game, resolution, bare, Duration::EndOfTurn)?;
                named.insert(permanent.slot());
            }
            Ok(Outcome::acted_on(run.state(), named))
        }
        // A replacement effect of its own that is no regeneration (see CR 614.8).
        NextTime::SurviveDestruction(objects) => {
            let mut left = run.permanents(objects);
            let mut named = Bitboard::EMPTY;
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let (game, resolution) = run.resolving();
                let shield = Continuous::NextTimeOf(permanent, OneTime::SurviveDestruction);
                start(game, resolution, shield, Duration::EndOfTurn)?;
                named.insert(permanent.slot());
            }
            Ok(Outcome::acted_on(run.state(), named))
        }
        // "Your next untap step" is that of the player whose ability this is, whoever controls the
        // permanent then ([`crate::turn`] returns it).
        NextTime::ReturnAsYouUntap(objects) => {
            let mut left = run.permanents(objects);
            let mut named = Bitboard::EMPTY;
            while let Some(permanent) = run.state().next_permanent(&mut left) {
                let (game, resolution) = run.resolving();
                let returns = OneTime::ReturnAsUntaps(resolution.controller());
                let returns = Continuous::NextTimeOf(permanent, returns);
                start(game, resolution, returns, Duration::Indefinite)?;
                named.insert(permanent.slot());
            }
            Ok(Outcome::acted_on(run.state(), named))
        }
    }
}

/// "[Players] skip their next [step or phase]", of each named player.
fn skip<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    next: Skip,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let mut count = 0;
    // A team that takes its turns together skips one step or turn (see CR 805.8).
    let named = game.state.turn_takers(named);
    for player in game.state.players_in_turn_order(named) {
        let skip = Continuous::SkipNext(player, next);
        start(game, resolution, skip, duration)?;
        count += 1;
    }
    Outcome::of(Bitboard::EMPTY, count)
}
