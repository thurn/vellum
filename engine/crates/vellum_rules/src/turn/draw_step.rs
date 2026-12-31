//! The cards that other players than the active one draw as a draw step begins.
//!
//! Implements: none. Adds to the draw step's turn-based action, which the parent module begins.

use vellum_card::Governed;
use vellum_kernel::Number as _;
use vellum_kernel::rule_changes::RuleKind;

use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;
use crate::zones::drawing;

/// "You draw a card during each opponent's draw step.": the draws that follow the active player's
/// own in the same turn-based action, before anyone receives priority (see [CR 504.1]): "First, the
/// active player draws a card. This turn-based action doesn't use the stack." The ruling on the
/// emblem of Teferi, Who Slows the Sunset: "They will draw a card during their draw step and then
/// you will draw a card during their draw step. No player gets priority to cast spells or activate
/// abilities between those card draws." Each object that says it makes one draw, and several
/// players draw in turn order (see CR 101.4). A draw step that several active players share is one
/// draw step, so such an object makes one draw in it.
///
/// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
#[cold]
#[inline(never)]
pub(super) fn others_draw<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let active = s.active_players();
    // One entry for each draw to make, by who makes it.
    let mut draws: Vec<Seat> = Vec::new();
    rule_change::each_maker(s, t, RuleKind::DrawsInOthersStep, &mut |_, id, you| {
        let Governed::DrawDuringDrawStepOf(players) = t.rule(id).what else {
            unreachable!("a rule change of the kind that draws in another player's draw step");
        };
        if active.any(|player| s.is_for(&players, player, you)) {
            draws.push(you);
        }
    });
    for player in s.players_in_turn_order(s.players()) {
        for _ in draws.iter().filter(|&&drawer| drawer == player) {
            // A replacement effect of the draw before may have ended the game.
            if s.outcome().is_some() {
                return Ok(());
            }
            drawing::draw(&mut Game::new(s, t, sink), player, L::Count::ONE)?;
        }
    }
    Ok(())
}
