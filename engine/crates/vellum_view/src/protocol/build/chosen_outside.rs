//! The revealed cards outside the game that a player is asked to choose among.

use vellum_engine::Layout;
use vellum_engine::state::Zone;
use vellum_protocol::protocol::{ObjectId, ObjectView, ZoneName};

use super::Moment;
use super::drawn::Drawing;

/// The cards outside the game that the open question asks the viewer to choose among, whoever owns
/// them, as an opponent chooses one of two that another player revealed (see CR 400.11b). `held`
/// names those already drawn.
pub(super) fn chosen_outside<L: Layout>(
    drawing: &Drawing<'_, L>,
    moment: Moment<'_, L>,
    held: &[ObjectId],
) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    let outside = d.object_candidates().filter(|&slot| {
        let object = drawing.obs.object(slot);
        object.zone() == Zone::Outside && !held.contains(&ObjectId::of(slot))
    });
    // The table has no place for another player's card outside the game, so it is drawn in no zone
    // and the prompt's tray holds it up, as an emblem is.
    outside
        .map(|slot| {
            let mut card = drawing.object(slot);
            card.zone = ZoneName::Nowhere;
            card
        })
        .collect()
}
