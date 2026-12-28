//! [`vellum_card::Effect::OneOf`]: "[do this] or [do that]", of which the controller, or the
//! player that [`vellum_card::ChoiceEffect::OneOfBy`] names, chooses one as the spell or ability
//! resolves.
//!
//! Implements: none. The choice module asks the question.

use vellum_card::{Effect, Prompt, Purpose};

use crate::card::Flow;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// Has `chooser` choose one of `effects` and carries it out (see [CR 608.2d]): "The player
/// can’t choose an option that’s illegal or impossible". Only the possible ones are offered, by
/// their places among those written, and nothing happens where none is. The outcome is that of
/// the instruction carried out.
///
/// Out of line: only a game with a card that says such an "or" comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Seat,
    effects: &'static [Effect],
) -> Flow {
    let mut offered: Vec<u8> = Vec::with_capacity(effects.len());
    for (place, effect) in (0..).zip(effects) {
        if possible(run, effect)? {
            offered.push(place);
        }
    }
    if offered.is_empty() {
        return run.carry_out_or_nothing(None);
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::OneOf);
    let place = choices::number_among(game, resolution, chooser, offered, prompt)?;
    run.carry_out(&effects[usize::from(place)])
}

/// Whether `effect` can be done at all: a choice of an object needs one to choose, and a door
/// to unlock or lock needs such a door. A sequence is as possible as its first instruction. An
/// instruction that only does nothing, as drawing no cards does, is still possible.
fn possible<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<bool, crate::fixed::Full> {
    if let Effect::Sequence([first, ..]) = effect {
        return possible(run, first);
    }
    if let Effect::Choose {
        among,
        optional: false,
        ..
    } = *effect
    {
        return Ok(!run.scene().objects(among).is_empty());
    }
    if let Effect::Doors { rooms, how } = *effect {
        return Ok(!crate::objects::room::doors(run, rooms, how)?.is_empty());
    }
    Ok(true)
}
