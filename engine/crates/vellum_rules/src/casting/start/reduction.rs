//! "It costs {N} less to cast this way", of a cast offered as an effect resolves
//! ([`vellum_card::CastTerms::costs_less`]).
//!
//! The reduction is held as that of the player's next spell is ([`vellum_card::NEXT_SPELL_COSTS_LESS`]),
//! from before the offer's options are found until after it. So whether the player can pay, what
//! the offer shows and the total cost all read it where they read every other reduction (see CR
//! 601.2f). The spell ends it as it becomes cast, and a player who declines has cast nothing with
//! it, so the offer then ends it.
//!
//! Implements: none. The reduction is one of those `continuous::spell_cost` applies.

use vellum_card::CastTerms;

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::state::{Continuous, Duration, RuleId, Subject};

/// Starts the reduction that `terms` say, if they say one, for the length of an offer to `player`,
/// and says which rule change the game numbered it. The caller ends it.
#[inline]
pub(super) fn begin<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
    terms: &CastTerms,
) -> Result<Option<RuleId>, Full> {
    let Some(rule) = terms.reduction() else {
        return Ok(None);
    };
    let rule = (game.table.rule_id(rule))
        .expect("the card table numbers the rule change of every reduction an offer says");
    let change = Continuous::Rule(Subject::Player(player), rule);
    (game.state).start_effect(resolution.entry.card(), change, Duration::EndOfTurn)?;
    Ok(Some(rule))
}
