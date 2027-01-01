//! A plain yes or no, and what an [`Effect::May`] does with the answer.
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{DamageInstruction, Effect, Objects};

use super::MAY;
use crate::bitboard::Bitboard;
use crate::card::{Flow, Prompt, Stop};
use crate::filter::Filter;
use crate::ids::Seat;
use crate::interpret::{Run, choices::yes_no};
use crate::layout::Layout;

/// Whether the question of an [`Effect::May`] over `effect` says nothing of what the effect does: it
/// is several instructions, and not one of the runs that [`instruction`] asks about by their first.
pub(in crate::interpret) const fn asks_plainly(effect: &Effect) -> bool {
    matches!(effect, Effect::Sequence([first, ..]) if !matches!(
        first,
        Effect::Search { .. } | Effect::Mill { .. } | Effect::Modify { .. }
    ))
}

/// Asks `player` the plain question ([`asks_plainly`]), before anything is done.
pub(crate) fn agrees<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let agreed = yes_no(game, resolution, player, MAY, Bitboard::EMPTY)?;
    if agreed {
        // "Do this only once each turn": the yes is the action taken (see CR 603.2h).
        run.took_optional_action()?;
    }
    Ok(agreed)
}

/// Asks `player` `prompt` about `about`, and carries out `effect` if they agree.
pub(super) fn asked<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    effect: &'static Effect,
    (prompt, about): (Prompt, Bitboard<L::Slot>),
    described: Filter,
) -> Flow {
    let (game, resolution) = run.resolving();
    let agreed = resolution.described_by(described, |resolution| {
        yes_no(game, resolution, player, prompt, about)
    })?;
    if agreed {
        // "Do this only once each turn": the yes is the action taken (see CR 603.2h).
        run.took_optional_action()?;
        run.carry_out(effect)?;
        // The player chose to draw (see [CR 608.2d]: "the player announces these while
        // applying the effect"). That choice satisfies "if you do" even when a replacement
        // effect replaces every draw.
        //
        // [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
        // Accepting damage pays the cost even if all of it is prevented (see CR 118.12): the
        // clause "checks whether the player chose to pay an optional cost or started to pay a
        // mandatory cost, regardless of what events actually occurred." Searching with a stated
        // quality can find nothing (see CR 701.23b). "If you don't" after moving revealed
        // cards asks what was chosen, though a replacement effect stops the moves.
        if matches!(
            effect,
            Effect::Draw { .. }
                | Effect::DealDamage { .. }
                | Effect::Damage(DamageInstruction::DealDamageFrom { .. })
                | Effect::PutIntoGraveyard(Objects::Those)
                | Effect::Search {
                    found: vellum_card::Found::OntoBattlefieldTappedWithoutShuffle,
                    ..
                }
        ) {
            run.count_as_done();
        }
        Ok(())
    } else {
        run.carry_out_or_nothing(None)
    }
}
