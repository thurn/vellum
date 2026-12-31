//! How a save names a cast: its card, its face and the options it pays.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{GameTable, Layout, State};

use super::{Act, CastingName, Obj};

/// The cast of the card in `slot`, which the save names `card`.
pub(super) fn act<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    card: Obj,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
) -> Act {
    let cast = s.copiable(slot).turned(t, face).face(t);
    let options = cast.casting;
    let granted = costs.granted_keyed();
    let given = granted
        .and_then(|number| t.keyed_grants().get(number))
        .map(|grant| CastingName::from(grant.option_on(cast)));
    // A granted emerge is told from a printed one, which has the same name.
    let given_by_code = granted.or(costs.has_granted_emerge().then_some(0));
    Act::Cast {
        card,
        back: face == FaceIx::BACK,
        face_down: face.is_face_down(),
        costs: options
            .iter()
            .enumerate()
            .filter(|&(i, _)| costs.bits() & (1 << i) != 0)
            .map(|(_, &option)| option.into())
            .chain(
                (costs.granted(cast))
                    .map(|index| cast.casting_option_with(index, t.keyed_grants()).into()),
            )
            .chain(costs.is_free().then_some(CastingName::WithoutPaying))
            .chain(costs.escapes().then_some(CastingName::Escape))
            .chain(costs.has_granted_mayhem().then_some(CastingName::Mayhem))
            .chain((costs.has_granted_harmonize()).then_some(CastingName::Harmonize))
            .chain(costs.discards_instead().then_some(CastingName::Alternative))
            .chain(costs.added_way().map(|_| CastingName::FromGraveyard))
            .chain(costs.has_granted_emerge().then_some(CastingName::Emerge))
            .chain(given)
            .collect(),
        granted: given_by_code.or(costs.added_way()),
        added: given_by_code.and(costs.added_way()),
    }
}
