//! Tapping a creature that the instruction before gave the ability's controller, and having it
//! attack a player ([`vellum_card::KeywordEffect::AttackAfterControl`]).
//!
//! Implements: none. States an attack as CR 508.4 says, which `zones::arrival` declares.

use vellum_card::{Objects, Players, Types};

use crate::actions::tap;
use crate::bitboard::Bitboard;
use crate::combat;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`vellum_card::KeywordEffect::AttackAfterControl`]: taps each of `creatures` that the ability's
/// controller controls now, and has it attack `player` (see [CR 508.4]): "if an effect states that a
/// creature is attacking, its controller chooses which defending player, planeswalker a defending
/// player controls, or battle a defending player protects it's attacking (unless the effect has
/// already specified)." Nothing is chosen, since the effect says whom, and nothing triggers on it:
/// "for the purposes of trigger events and effects, they never “attacked.”"
///
/// It is tapped and doesn't attack where it can't be an attacking creature: outside combat, under a
/// player who isn't the attacking player, once it is no creature, or when `player` has left the game
/// (see [CR 508.4b]): "that player is no longer in the game when the effect resolves, the creature
/// doesn't become an attacking creature." One that was blocking left combat as its controller
/// changed (see CR 506.4). The outcome is the creatures it tapped or found tapped.
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
/// [CR 508.4b]: https://yawgatog.com/resources/magic-rules/#R5084b
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    creatures: Objects,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    // The change of control may have left the layer results out of date.
    layers::refresh(game.state, game.table, game.sink)?;
    let you = run.resolution().controller();
    let whom = run.one(player);
    // A player who copied the ability may be the player it names. They controlled the creature
    // already, so they gained control of nothing.
    if whom == Some(you) {
        return Ok(Outcome::NOTHING);
    }
    let s = run.state();
    let gained = (run.permanents(creatures).slots()).filter(|slot| s.controller(slot) == you);
    if gained.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let permanents = run.state().permanents_in(gained);
    let outcome = tap::tap_named(run, permanents)?;
    let s = run.state();
    let Some(whom) = whom.filter(|&whom| {
        combat::in_combat(s.turn().step())
            && s.turn().active() == you
            && s.defending_players().contains(whom)
    }) else {
        return Ok(outcome);
    };
    let game = run.game();
    let mut left = game.state.permanents_in(gained);
    let mut attacking = Bitboard::EMPTY;
    while let Some(permanent) = game.state.next_permanent(&mut left) {
        let types = game.state.derived(permanent.slot()).types;
        if types.contains(Types::CREATURE) && !types.contains(Types::BATTLE) {
            if game.state.object(permanent.slot()).is_blocking() {
                game.state.remove_from_combat(permanent);
            }
            game.state.declare_attacker(permanent, whom);
            attacking.insert(permanent.slot());
        }
    }
    if !attacking.is_empty() {
        // A static ability may ask which creatures are attacking, or are unblocked.
        game.state.unblocked_changed();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    Ok(outcome)
}
