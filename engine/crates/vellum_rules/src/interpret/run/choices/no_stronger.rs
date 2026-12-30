//! "Choose a creature you control, then each opponent chooses a creature they control with equal or
//! lesser power" ([`vellum_card::JointChoice::NoStrongerThanYours`]).
//!
//! Implements: none. Other modules own turn order (see CR 101.4) and the questions.

use vellum_card::{Filter, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The controller chooses one of the permanents they control that `among` accepts, and then each
/// opponent in turn order chooses one of theirs with no more power (see CR 608.2d). None of these is
/// a target. A controller with nothing to choose has set no power to compare with, so nobody else
/// is asked and nothing is chosen. An opponent with nothing weak enough is passed over.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    let you = run.you();
    let yours = candidates.filter(|slot| run.state().controller(slot) == you);
    if yours.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let first = pick(run, you, among, yours)?;
    let limit = run.state().power(run.scene().t, first);
    let mut chosen = Bitboard::single(first);
    for opponent in run.in_turn_order(Players::EachOpponent) {
        let table = run.scene().t;
        let theirs = candidates.filter(|slot| {
            run.state().controller(slot) == opponent && run.state().power(table, slot) <= limit
        });
        if !theirs.is_empty() {
            chosen.insert(pick(run, opponent, among, theirs)?);
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// `player`'s choice of one of `offered`, which every player learns before the next is made (see
/// CR 101.4).
fn pick<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    among: Filter,
    offered: Bitboard<L::Slot>,
) -> Result<L::Slot, Stop> {
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let (game, resolution) = run.resolving();
    let picked = resolution.described_by(among, |resolution| {
        choices::pick(game, resolution, player, offered, prompt)
    })?;
    let source_controller = run.resolution().entry.controller();
    let game = run.game();
    game.sink.note(Event::PermanentAffected {
        object: game.state.object_ref(picked),
        controller: player,
        source_controller,
        impact: None,
    });
    Ok(picked)
}
