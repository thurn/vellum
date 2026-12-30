//! "Each player chooses a color. Then exile each permanent unless it's colorless or it's only
//! the color its controller chose." ([`vellum_card::JointChoice::KeepColorByController`]).
//!
//! Implements: none. The order of choices, colors and exile belong to other modules.

use vellum_card::{ChosenKind, Colors, Players};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

use crate::actions::exile::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Asks each player in turn order for a color (see CR 101.4) and tells it at once. Then every
/// permanent that has a color and isn't only its controller's chosen one is exiled, all at the
/// same time (see CR 608.2c: "The controller of the spell or ability follows its instructions in
/// the order written."). A colorless permanent has no color to lose it by (see CR 105.2c: "A
/// colorless object has no color."). Controllers are read after every choice, as the exile
/// happens (see CR 109.5).
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let mut chosen = Vec::new();
    for player in run.in_turn_order(Players::EachPlayer).collect::<Vec<_>>() {
        let (game, resolution) = run.resolving();
        let about = Bitboard::EMPTY;
        let value = choices::catalog(game, resolution, player, ChosenKind::Color, about)?;
        let ChosenValue::Color(color) = value else {
            unreachable!("a color catalog answers with a color")
        };
        chosen.push((player, color));
        run.game().sink.note(Event::ValueChosen { player, value });
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let table = run.scene().t;
    let state = run.state();
    let exiled = state.permanents().slots().filter(|slot| {
        let colors: Colors = state.colors(table, slot);
        let controller = state.controller(slot);
        !colors.is_empty()
            && !chosen
                .iter()
                .any(|&(player, color)| player == controller && color == colors)
    });
    let exiled = run.without_protected_tokens(exiled);
    if exiled.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(exiled)?;
    let taker = run.taker();
    exile(run.game(), taker, exiled)?;
    Ok(run.now_exiled(exiled)?)
}
