//! Gaining control of a spell on the stack. The spell's controller follows its instructions as
//! it resolves, and a permanent spell enters "under the control of the spell's controller"
//! (see CR 608.3a), so changing the controller of the spell is all there is to do: no duration
//! and no layer is involved.
//!
//! Implements: none. Carries out [`StackEffect::GainControl`] under its callers' rules.
//!
//! [`StackEffect::GainControl`]: vellum_card::StackEffect::GainControl

use vellum_card::Objects;

use crate::card::Flow;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::event::Event;

/// [`StackEffect::GainControl`](vellum_card::StackEffect::GainControl): the resolving ability's
/// controller gains control of the spell `of` names. Nothing happens to a spell that has left
/// the stack or that they control already, or for a player who has left the game (see
/// CR 800.4b): "If an object would change to the control of a player who has left the game, it
/// doesn't."
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>, of: Objects) -> Flow {
    run.carry_out_or_nothing(None)?;
    let Some(slot) = run.scene().objects(of).min(|slot| slot) else {
        return Ok(());
    };
    let player = run.you();
    let game = run.game();
    if game.state.has_departures() && !game.state.players().contains(player) {
        return Ok(());
    }
    let object = game.state.object_ref(slot);
    let Some(spell) = game.state.spell(object) else {
        return Ok(());
    };
    if !game.state.take_spell(spell, player)? {
        return Ok(());
    }
    game.settle(Event::GainControl { object, player })?;
    run.count_as_done();
    Ok(())
}
