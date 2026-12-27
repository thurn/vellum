//! Ignoring the effect of a permanent's static ability (see CR 116.2d).
//!
//! Implements: none. Starts the entry that [`crate::game::ignoring`] reads.

use vellum_card::{IGNORED, Objects};

use crate::bitboard::Bitboard;
use crate::continuous::change_rule_about;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Duration;

/// [`KeywordEffect::IgnoreThis`](vellum_card::KeywordEffect::IgnoreThis): the player who took the
/// special action ignores the effect of its permanent until end of turn. One that left as the cost
/// was paid is a new object wherever it is, so nothing happens. The outcome is the permanent.
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let mut this = run.permanents(Objects::This);
    let Some(permanent) = run.state().next_permanent(&mut this) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    change_rule_about(game, resolution, &IGNORED, permanent, Duration::EndOfTurn)?;
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(permanent.slot()),
    ))
}
