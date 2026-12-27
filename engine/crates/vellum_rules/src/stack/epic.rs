//! Epic ([CR 702.50]), as a spell with it finishes following its instructions.
//!
//! Implements: CR 702.50
//!
//! [CR 702.50]: https://yawgatog.com/resources/magic-rules/#R70250

use vellum_card::ability::EPIC_LOCK;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx};
use crate::continuous;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::stack::delayed_triggers;
use crate::state::Duration;

/// Carries out both of epic's spell abilities for the spell `resolution` resolved, if it has epic
/// ([CR 702.50a]): "“Epic” means “For the rest of the game, you can’t cast spells,” and “At the
/// beginning of each of your upkeeps for the rest of the game, copy this spell except for its epic
/// ability. If the spell has any targets, you may choose new targets for the copy.”"
///
/// The first is a rule change that never ends. The second creates the delayed ability of the
/// spell's face ([`Ability::epic`]), and the state keeps the spell as it is now for that ability to
/// copy ([`crate::State::keep_epic_spell`]). A copy of the spell that has epic, as one made while
/// the spell was on the stack does, does the same for its own controller. A copy that the delayed
/// ability made has no epic, and neither has a copy of that copy.
///
/// Only casting is stopped ([CR 702.50b]): "A player can’t cast spells once a spell with epic they
/// control resolves, but effects (such as the epic ability itself) can still put copies of spells
/// onto the stack."
///
/// [CR 702.50a]: https://yawgatog.com/resources/magic-rules/#R70250a
/// [CR 702.50b]: https://yawgatog.com/resources/magic-rules/#R70250b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the resolving spell"
)]
pub(super) fn begin<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
) -> Result<(), Full> {
    let entry = &resolution.entry;
    let face = game.table.def(entry.card()).face(entry.face());
    let Some(index) = face.abilities.iter().position(Ability::is_epic) else {
        return Ok(());
    };
    // No spell with epic moves itself, so it is still on the stack.
    let Some(spell) = entry.spell().and_then(|spell| game.state.spell(spell)) else {
        return Ok(());
    };
    if game.state.copiable(spell.slot()).lacks_epic() {
        return Ok(());
    }
    let you = PlayerSet::only(entry.controller());
    continuous::change_rule(game, resolution, &EPIC_LOCK, you, Duration::Indefinite)?;
    let shares = resolution.damage_shares.clone();
    game.state
        .keep_epic_spell(game.table, spell, entry, shares)?;
    let ability = AbilityIx::new(u8::try_from(index).expect("a face has fewer than 256 abilities"));
    let of = delayed_triggers::source(resolution, ability);
    game.state
        .delay_trigger(game.sink, of, L::Count::default(), Bitboard::EMPTY, None)
}
