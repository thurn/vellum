//! Champion ([CR 702.72]).
//!
//! The exiled card remembers the permanent that championed it, as any card "exiled with" a
//! permanent does ([`linked`]), and champion's other ability returns the card that remembers it.
//!
//! [CR 702.72]: https://yawgatog.com/resources/magic-rules/#R70272

use vellum_card::{Filter, Objects, Prompt, Purpose};

use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::objects::linked;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::state::{ObjectRef, Zone};

/// [`KeywordEffect::Champion`](vellum_card::KeywordEffect::Champion) ([CR 702.72a]): "When this
/// permanent enters, sacrifice it unless you exile another [object] you control".
///
/// The controller of the ability chooses as it resolves whether to exile one of the other
/// permanents they control that `quality` accepts, and which. It is no target. With none there is
/// nothing to ask. The card is linked to the permanent the ability is on ([CR 702.72b]): "The two
/// abilities represented by champion are linked." If nothing was exiled, that permanent is
/// sacrificed, unless it has left the battlefield or another player controls it by now
/// ([`sacrifice::instruction`]).
///
/// A permanent that has left the battlefield does not stop its controller from exiling one, which
/// then stays in exile, because the other ability has already triggered and returned nothing.
///
/// The outcome is the card exiled, or else the permanent sacrificed.
///
/// [CR 702.72a]: https://yawgatog.com/resources/magic-rules/#R70272a
/// [CR 702.72b]: https://yawgatog.com/resources/magic-rules/#R70272b
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    quality: Filter,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let (state, you) = (run.state(), run.you());
    let mut others = state
        .in_zone(Zone::Battlefield)
        .filter(|slot| state.controller(slot) == you);
    // A new object in the slot the source left is another permanent (see CR 400.7).
    if state.is_current(source) {
        others.remove(source.slot);
    }
    let able = run.scene().passing(others, quality);
    let able = run.without_protected_tokens(able);
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ExileCost).most(1);
    if let Some(slot) = choices::may_pick(game, resolution, you, able, prompt)? {
        let watched = run.game().table.listens_anywhere().hears(EventKind::Acted);
        let championed = if watched {
            Some(remember(run, slot)?)
        } else {
            None
        };
        let exiled = linked::exile_objects(run, Bitboard::single(slot), source)?;
        if exiled.did {
            if let Some(championed) = championed {
                let game = run.game();
                trigger::championed(game.state, game.table, you, source, championed)?;
            }
            return Ok(exiled);
        }
    }
    Ok(sacrifice::instruction(run, Objects::This)?)
}

/// Keeps what the permanent in `slot`, about to be exiled by a champion ability, is now, for the
/// triggers on what was championed (see CR 702.72c). Returns that permanent.
#[cold]
#[inline(never)]
fn remember<L: Layout>(run: &mut Run<'_, '_, L>, slot: L::Slot) -> Result<ObjectRef<L>, Full> {
    let game = run.game();
    crate::continuous::layers::rederive(game.state, game.table)?;
    let object = game.state.object_ref(slot);
    if let Some(permanent) = game.state.permanent(object) {
        game.state.record_last_known(game.table, permanent)?;
    }
    Ok(object)
}
