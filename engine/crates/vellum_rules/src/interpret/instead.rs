//! [`Effect::ExiledInstead`](vellum_card::Effect::ExiledInstead): a resolving spell or ability
//! starts a replacement effect on the permanents it names (see [CR 614.1a]): "Effects that use the
//! word “instead” are replacement effects." A burn spell says "If that creature would die this
//! turn, exile it instead", and unearth says "If it would leave the battlefield, exile it
//! instead of putting it anywhere else."
//!
//! Each permanent gets an Effects-store entry whose [`MoveReplacement`] every later move of it
//! applies (the replacement module's `moving`), so the move to a graveyard or elsewhere never
//! happens and nothing triggers on it (see [CR 614.6]): "If an event is replaced, it never happens." The set of
//! permanents is fixed as the instruction resolves (see [CR 611.2c]). The entry is on the
//! object, so a permanent that leaves and comes back is a new object without it (see
//! [CR 400.7]).
//!
//! Implements: none. It starts an effect that the replacement module applies.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_card::{Departure, Objects};

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::EventKind;
use crate::state::{Continuous, Duration, MoveReplacement};

/// Starts the replacement on each permanent `objects` names. [`Departure::Dying`] replaces a
/// move to a graveyard until end of turn: a permanent that "dies" is "put into a graveyard from
/// the battlefield" (see [CR 700.4]), and the entry ends anyway when the permanent leaves.
/// [`Departure::Leaving`] replaces every move off the battlefield for as long as the permanent
/// stays. The outcome is the one carried in, so the instructions after name the same objects.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    of: Departure,
) -> Result<Outcome<L>, Full> {
    let (replacement, duration) = match of {
        Departure::Dying => (
            MoveReplacement::ExileInsteadOfGraveyard,
            Duration::EndOfTurn,
        ),
        Departure::DyingIndefinitely => (
            MoveReplacement::ExileInsteadOfGraveyard,
            Duration::Indefinite,
        ),
        Departure::Leaving => (MoveReplacement::ExileInsteadOfLeaving, Duration::Indefinite),
    };
    let permanents = run.in_game_order(run.permanents(objects).slots())?;
    let source = run.resolution().entry.card();
    for &slot in permanents.as_slice() {
        let object = run.state().object_ref(slot);
        let goes = Continuous::Move(object, replacement);
        let by = run.resolution().entry.controller();
        let game = run.game();
        game.state.start_effect(source, goes, duration)?;
        // "A spell or ability you control exiles one or more permanents" asks whose effect it is.
        if game.table.listens_anywhere().hears(EventKind::PutIntoExile) {
            game.state.note_who_exiles_instead(slot, by)?;
        }
    }
    Ok(run.outcome())
}
