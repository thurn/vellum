//! The cards outside the game that a player is asked to choose among.

use vellum_engine::state::Zone;
use vellum_engine::{Choice, Layout, Opt};
use vellum_protocol::protocol::{ObjectId, ObjectView, ZoneName};

use super::Moment;
use super::drawn::Drawing;

/// The cards outside the game that the open question asks the viewer to choose among, whoever owns
/// them: those that another player revealed for an opponent to choose from, and the searcher's own
/// in a search of their library "and/or outside the game" (see CR 400.11b). A choice that may end
/// with nothing chosen offers its cards as options beside that end, and any other as a set of
/// objects, so both are read. `held` names those already drawn.
pub(super) fn chosen_outside<L: Layout>(
    drawing: &Drawing<'_, L>,
    moment: Moment<'_, L>,
    held: &[ObjectId],
) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    let options = (0..d.len()).filter_map(|i| match d.candidates.option(Choice::at(i)) {
        Some(Opt::Object(slot)) => Some(slot),
        _ => None,
    });
    let outside = d.object_candidates().chain(options).filter(|&slot| {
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
