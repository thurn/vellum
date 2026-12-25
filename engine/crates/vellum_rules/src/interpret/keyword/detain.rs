//! Detaining permanents ([CR 701.35]).
//!
//! [CR 701.35]: https://yawgatog.com/resources/magic-rules/#R70135

use vellum_card::{DETAINED, Objects};

use crate::bitboard::Bitboard;
use crate::continuous::change_rule_about;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Duration;

/// [`KeywordEffect::Detain`](vellum_card::KeywordEffect::Detain): each of the permanents
/// `objects` names is detained ([CR 701.35a]): "Until the next turn of the controller of that
/// spell or ability, that permanent can’t attack or block and its activated abilities can’t be
/// activated." One that attacks or blocks already is not removed from combat. The outcome is the
/// permanents detained.
///
/// [CR 701.35a]: https://yawgatog.com/resources/magic-rules/#R70135a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let duration = Duration::until_your_next_turn(run.resolution().entry.controller());
    let mut left = run.permanents(objects);
    let mut detained = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        for rule in &DETAINED {
            change_rule_about(game, resolution, rule, permanent, duration)?;
        }
        detained.insert(permanent.slot());
    }
    Ok(Outcome::acted_on(run.state(), detained))
}
