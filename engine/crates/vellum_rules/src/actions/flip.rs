//! Permanents with flipped status (CR 710.4).
//!
//! Implements: CR 710.4

use vellum_card::Objects;
use vellum_card::definition::Shape;

use super::transform;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::{Flag, Zone};

/// [`vellum_card::Effect::ReturnFlipped`]: each card returns to the battlefield under its owner's
/// control with its alternative characteristics, as a new permanent with flipped status (see
/// [CR 710.2]). The outcome is the permanents that entered.
///
/// [CR 710.2]: https://yawgatog.com/resources/magic-rules/#R7102
#[cold]
#[inline(never)]
pub(crate) fn return_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    let cards = run.elsewhere_than(cards, Zone::Battlefield);
    let taker = run.taker();
    for &slot in run.in_game_order(cards)?.iter() {
        let card = run.state().object_ref(slot);
        transform::return_flipped(run.game(), taker, card)?;
    }
    let entered = run.now_in(cards, Zone::Battlefield);
    for &slot in run.in_game_order(entered.objects)?.iter() {
        let game = run.game();
        if game.state.copiable(slot).shape(game.table) == Shape::Flip
            && let Some(permanent) = game.state.permanent_at(slot)
        {
            game.state.flip_permanent(permanent, true);
        }
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(entered)
}

/// Sets flipped status once. [CR 710.4] says "Once a permanent is flipped, it’s
/// impossible for it to become unflipped. However, if a flipped permanent leaves
/// the battlefield, it retains no memory of its status."
///
/// [CR 710.4]: https://yawgatog.com/resources/magic-rules/#R7104
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.scene().objects(objects);
    let mut affected = Bitboard::EMPTY;
    for &slot in run.in_game_order(objects)?.iter() {
        let game = run.game();
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        let object = game.state.object(slot);
        if object.flags().has(Flag::Flipped) {
            continue;
        }
        let use_alternative = !object.face().is_face_down()
            && game.state.copiable(slot).shape(game.table) == Shape::Flip;
        game.state.flip_permanent(permanent, use_alternative);
        affected.insert(slot);
    }
    if !affected.is_empty() {
        let game = run.game();
        layers::refresh(game.state, game.table, game.sink)?;
        crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    }
    Ok(Outcome::acted_on(run.state(), affected))
}
