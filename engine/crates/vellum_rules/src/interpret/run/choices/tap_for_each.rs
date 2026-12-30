//! "For each opponent, tap up to one untapped creature you control. When you do, ..."
//! ([`vellum_card::JointChoice::TapOneForEach`]).
//!
//! Implements: none. The tap module declares tapping, and the delayed-trigger module reflexive
//! abilities.

use vellum_card::{AbilityIx, Filter, Objects, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event;
use crate::stack::delayed_triggers;
use crate::table::Capability;

/// The controller picks up to one untapped permanent that `among` accepts for each of `players`,
/// in turn order from the active player and never one picked already, as the instruction is reached
/// (see CR 608.2d). A player for whom nothing is left is passed over. Then all of them are tapped
/// as one event, and the reflexive ability at `then` triggers once for each that became tapped
/// ([CR 603.12a]): "the reflexive triggered ability will trigger once for each of those times." Each
/// keeps the player its permanent was picked for and that permanent. The outcome is every permanent
/// tapped.
///
/// [CR 603.12a]: https://yawgatog.com/resources/magic-rules/#R60312a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    then: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut picked = Vec::new();
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        // Read again for each player, since picking one of a stack of tokens gives it a slot.
        let permanents = run.state().permanents().slots();
        let left = run
            .scene()
            .passing(permanents, among)
            .filter(|slot| !chosen.contains(slot) && !run.state().object(slot).is_tapped());
        if left.is_empty() {
            break;
        }
        run.registers.that_player = Some(player);
        let (game, resolution) = run.resolving();
        let pick = resolution.described_by(among, |resolution| {
            choices::pick_or_end(game, resolution, you, left, prompt)
        })?;
        if let Some(slot) = pick {
            chosen.insert(slot);
            picked.push((player, slot));
        }
    }
    let mut permanents = run.state().permanents_in(chosen);
    while let Some(permanent) = run.state().next_permanent(&mut permanents) {
        let game = run.game();
        event::tap_together_by(game.state, game.table, game.sink, permanent, Some(you))?;
        if run.game().table.can(Capability::ReadsKeptObjects) {
            run.keep_tapped(permanent.slot());
        }
    }
    let tapped = chosen.filter(|slot| run.state().object(slot).is_tapped());
    for (player, slot) in picked {
        if !tapped.contains(slot) {
            continue;
        }
        run.registers.that_player = Some(player);
        let one = Outcome::acted_on(run.state(), Bitboard::single(slot));
        run.set_outcome(one);
        delayed_triggers::reflexive(run, None, then, None, Some(&Objects::Those))?;
    }
    Ok(Outcome::acted_on(run.state(), tapped))
}
