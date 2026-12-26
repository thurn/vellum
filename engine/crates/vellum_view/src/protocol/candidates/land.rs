//! Playing a card as a land, by the face it is played with.

use vellum_engine::card::{FaceIx, Types};
use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::super::{Candidate, ObjectId, face_name};
use super::card_arg;

/// The candidate that plays the card in `slot` as a land, with its face `face` or, if none is
/// given, with its first face that is a land
/// ([CR 712.9](https://yawgatog.com/resources/magic-rules/#R7129): "A player playing a modal
/// double-faced card ... as a land chooses one of its faces that's a land before putting it onto
/// the battlefield"). Its label names that face, as Sink into Stupor plays as Soporific Springs.
pub(super) fn play<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> (Msg, Candidate) {
    let first = || {
        let def = t.def(obs.card(slot)?);
        (def.face_ixs()).find(|&ix| def.face(ix).types.intersects(Types::LAND))
    };
    let name = face
        .or_else(first)
        .and_then(|ix| face_name(t, obs, slot, ix));
    let label = Msg::prompt_candidate_play_card(card_arg(name));
    let slot = ObjectId::of(slot);
    let face = face.map(FaceIx::get);
    (label, Candidate::PlayLand { slot, face })
}
