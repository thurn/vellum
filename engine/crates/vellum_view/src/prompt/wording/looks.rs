//! The words of a look at cards, by where the cards picked go, and of a cost that puts cards from
//! exile into graveyards.

use super::said::Said;
use vellum_engine::Zone;
use vellum_engine::card::{FaceDownWay, Part, Place};
use vellum_messages::Msg;

/// What a look asks when it puts `most` of the cards onto the battlefield face down.
pub(super) fn turned_face_down(way: FaceDownWay, most: i64) -> Msg {
    match way {
        FaceDownWay::Manifest => Msg::prompt_look_battlefield_manifest(most),
        FaceDownWay::Cloak => Msg::prompt_look_battlefield_cloak(most),
        FaceDownWay::ArtifactCreature5_5
        | FaceDownWay::TypedArtifactCreature(_)
        | FaceDownWay::TypedCreature(_)
        | FaceDownWay::CreatureWithAbilities(_) => Msg::prompt_look_battlefield_title(most),
    }
}

/// What a cost asks that puts `most` cards from exile into their owners' graveyards: cards opponents
/// own, or a card exiled with the permanent named `with`.
pub(super) fn processed(with: Option<&str>, most: i64) -> Msg {
    with.map_or_else(
        || Msg::prompt_process_title(most),
        Msg::prompt_process_linked,
    )
}

/// An optional pick asks whether to take a card, then which card. The tray answers both
/// questions with one submission. A look at a library is headed by the count, with the
/// destination in the instruction below. A pick from another zone, such as the player's own
/// hand for Show and Tell, is titled by the question itself (`sybcO8S7x6A 26:33.5`).
pub(super) fn pick_from_look(
    zone: Option<Zone>,
    to: Place,
    part: Part,
    most: i64,
    what: Option<&str>,
) -> Said {
    let asks = part == Part::Whether;
    let up_to_one = asks
        && most == 1
        && zone == Some(Zone::Library)
        && matches!(to, Place::Battlefield | Place::Top);
    let question = asks && !up_to_one;
    let named = what
        .filter(|_| most <= 1)
        .and_then(|what| of_what(to, question, what));
    let instruction = named.unwrap_or_else(|| of_them(to, question, most));
    if up_to_one {
        Said {
            subtitle: instruction,
            ..Said::picks(Msg::prompt_modes_up_to(most))
        }
    } else {
        Said::picks(instruction).declining()
    }
}

/// What a look at cards asks when it sends `most` of them to `to`: a question when taking none
/// is allowed.
pub(super) fn of_them(to: Place, asks: bool, most: i64) -> Msg {
    match (to, asks) {
        (Place::Hand, false) => Msg::prompt_look_hand_title(most),
        (Place::Hand, true) => Msg::prompt_look_hand_whether(most),
        (Place::Exile, false) => Msg::prompt_look_exile_title(most),
        (Place::Exile, true) => Msg::prompt_look_exile_whether(most),
        (Place::Top | Place::OnTop, false) => Msg::prompt_look_top_title(most),
        (Place::Top | Place::OnTop, true) => Msg::prompt_look_top_whether(most),
        (Place::Bottom, false) => Msg::prompt_look_bottom_title(most),
        (Place::Bottom, true) => Msg::prompt_look_bottom_whether(most),
        (Place::Graveyard, false) => Msg::prompt_look_graveyard_to_title(most),
        (Place::Graveyard, true) => Msg::prompt_look_graveyard_to_whether(most),
        (Place::Battlefield, false) => Msg::prompt_look_battlefield_title(most),
        (Place::Battlefield, true) => Msg::prompt_look_battlefield_whether(most),
        // A browser's heading. A look at cards has no labelled piles.
        (Place::None | Place::LeftPile | Place::RightPile, _) => Msg::prompt_look_none_title(),
    }
}

/// What a look at cards asks when the decision names the filter its one card passes, as
/// [`of_them`] does with that card in place of "one of them". None where the look sends its
/// cards nowhere.
pub(super) fn of_what(to: Place, asks: bool, what: &str) -> Option<Msg> {
    Some(match (to, asks) {
        (Place::Hand, false) => Msg::prompt_look_hand_named(what),
        (Place::Hand, true) => Msg::prompt_look_hand_named_whether(what),
        (Place::Exile, false) => Msg::prompt_look_exile_named(what),
        (Place::Exile, true) => Msg::prompt_look_exile_named_whether(what),
        (Place::Top | Place::OnTop, false) => Msg::prompt_look_top_named(what),
        (Place::Top | Place::OnTop, true) => Msg::prompt_look_top_named_whether(what),
        (Place::Bottom, false) => Msg::prompt_look_bottom_named(what),
        (Place::Bottom, true) => Msg::prompt_look_bottom_named_whether(what),
        (Place::Graveyard, false) => Msg::prompt_look_graveyard_to_named(what),
        (Place::Graveyard, true) => Msg::prompt_look_graveyard_to_named_whether(what),
        (Place::Battlefield, false) => Msg::prompt_look_battlefield_named(what),
        (Place::Battlefield, true) => Msg::prompt_look_battlefield_named_whether(what),
        (Place::None | Place::LeftPile | Place::RightPile, _) => return None,
    })
}
