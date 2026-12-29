//! Mobilize when granted by another permanent ([CR 702.181]).
//!
//! [CR 702.181]: https://yawgatog.com/resources/magic-rules/#R702181

use vellum_card::{Amount, Arrival, CardDef, Players};

use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::stack::delayed_triggers;
use crate::state::TriggeredAbility;
use crate::zones::tokens;

/// [`KeywordEffect::Mobilize`](vellum_card::KeywordEffect::Mobilize) ([CR 702.181a]): "Whenever
/// this creature attacks, create X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice
/// them at the beginning of the next end step."
///
/// The count is read on resolution using last known values if the attacking creature has already
/// left the battlefield (see CR 608.2h). When tokens are created, the delayed sacrifice ability
/// ([`TriggeredAbility::mobilize_sacrifice`]) carries them without requiring the creature's face
/// to list the delayed trigger.
///
/// [CR 702.181a]: https://yawgatog.com/resources/magic-rules/#R702181a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    count: Amount,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let outcome = tokens::create_instruction(
        run,
        Players::You,
        token,
        count,
        const { Arrival::attacking(Players::EachOpponent) },
    )?;
    if !outcome.objects.is_empty() {
        let (game, resolution) = run.resolving();
        let of = delayed_triggers::source_of(resolution, TriggeredAbility::mobilize_sacrifice());
        game.state.delay_trigger(
            game.sink,
            of,
            L::Count::default(),
            outcome.objects,
            None,
        )?;
    }
    Ok(outcome)
}
