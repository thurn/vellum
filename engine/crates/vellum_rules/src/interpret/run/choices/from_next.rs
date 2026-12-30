//! Choices each player makes among what a neighbor controls.
//!
//! Implements: none. The parent module's rules give the choices and the control.

use vellum_card::{Filter, Players, Prompt, Purpose, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// [`ChoiceEffect::ClaimFromNext`](vellum_card::ChoiceEffect::ClaimFromNext): starting with you and
/// going to the left if `left`, else to the right, each player chooses one of the permanents
/// `among` accepts that the next player that way controls (see CR 608.2d). Then each takes the one
/// they chose, all at once and for the rest of the game. A player who has left the game is not
/// among the neighbors (see CR 800.4a), and one whose neighbor has nothing to choose chooses
/// nothing.
#[cold]
#[inline(never)]
pub(super) fn claim<L: Layout>(
    run: &mut Run<'_, '_, L>,
    left: bool,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let you = run.you();
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    let mut claims: Vec<(L::Slot, Seat)> = Vec::new();
    // Every earlier choice, which each later chooser is shown.
    let mut chosen = Bitboard::EMPTY;
    let mut chooser = you;
    for _ in 0..run.state().players().count() {
        let Some(next) = run.state().seated_beside(chooser, left) else {
            break;
        };
        let theirs = candidates.filter(|slot| run.state().controller(slot) == next);
        if !theirs.is_empty() {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose).most(1);
            let slot = resolution.described_by(among, |resolution| {
                choices::pick_about(game, resolution, chooser, theirs, prompt, chosen)
            })?;
            chosen.insert(slot);
            claims.push((slot, chooser));
        }
        chooser = next;
        if chooser == you {
            break;
        }
    }
    Ok(crate::continuous::control::take_all(run, &claims)?)
}

/// [`ChoiceEffect::EachChoosesByType`](vellum_card::ChoiceEffect::EachChoosesByType): each player,
/// in turn order starting with you (see CR 101.4), chooses for each of `types` a permanent of that
/// type among those that the players `of` names control, with the chooser as "that player" in it.
/// One permanent may be chosen for two types (see CR 205.2b). The outcome is every permanent
/// chosen, for the next instruction to act on at once.
#[cold]
#[inline(never)]
pub(super) fn by_type<L: Layout>(
    run: &mut Run<'_, '_, L>,
    types: &[Types],
    of: &Players,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let you = run.you();
    let everyone = run.scene().players(Players::EachPlayer);
    let choosers: Vec<Seat> = (run.state())
        .players_in_turn_order_from(you, everyone)
        .collect();
    let mut chosen = Bitboard::EMPTY;
    for chooser in choosers {
        let outer = run.registers.that_player.replace(chooser);
        let owners = run.scene().players(*of);
        run.registers.that_player = outer;
        for &kind in types {
            // Read again for each, since a pick splits a token from its stack.
            let permanents = run.state().permanents().slots();
            let pool = permanents.filter(|slot| owners.contains(run.state().controller(slot)));
            let filter = Filter::Types(kind);
            let theirs = run.scene().passing(pool, filter);
            if theirs.is_empty() {
                continue;
            }
            let (game, resolution) = run.resolving();
            // A permanent already chosen is collapsed apart from its twins: taking it again
            // destroys one permanent, and taking a twin destroys two.
            let distinct = crate::engine::collapse(game.state, theirs & !chosen)
                | crate::engine::collapse(game.state, theirs & chosen);
            let prompt = Prompt::new(Purpose::Choose).most(1);
            let slot = resolution.described_by(filter, |resolution| {
                choices::pick_prepared(game, resolution, chooser, distinct, prompt, chosen)
            })?;
            chosen.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}
