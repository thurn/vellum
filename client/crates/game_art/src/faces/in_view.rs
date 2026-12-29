//! The faces of the cards a player can see now, whose scans the host downloads first, and which
//! cards outside a hand are shown in its fan.

use kit_ui::input::FaceId;
use vellum_protocol::protocol::{ObjectView, PlayerView, ZoneName};

use super::FaceList;

/// Whether `object` has a graveyard permission for its owner or an exile casting permission for
/// the viewer, including one that starts on a later turn, or a public permission for an opponent, or is
/// in the command zone. The table
/// shows these known cards at the end of the hand row until they are cast or their permission
/// expires. A card in the command zone lies at the end of its owner's hand row, where MTG
/// Arena's Brawl shows a commander (`woCWwYZ7hcs` 16:50), and every side's command zone is
/// shown so because the zone is public. So does a card the viewer may play from outside the game,
/// which is an object of their view only while they may, and a card in an opponent's hand that the
/// viewer may play from there.
pub fn in_hand_fan(object: &ObjectView) -> bool {
    matches!(object.zone, ZoneName::Command | ZoneName::Sideboard)
        || (object.castable_from_graveyard && object.zone == ZoneName::Graveyard)
        || (object.playable_from_their_hand && object.zone == ZoneName::Hand)
        || ((object.castable_from_exile
            || object.castable_from_exile_later
            || object.opponent_exile_player.is_some())
            && object.zone == ZoneName::Exile
            && object.name.is_some())
}

/// Cards the viewer can put in either pile during this break, including any
/// basic they can choose before the next view arrives.
pub fn sideboard_cards(view: &PlayerView) -> impl Iterator<Item = &str> {
    view.match_view
        .as_ref()
        .and_then(|m| m.sideboard.as_ref())
        .into_iter()
        .flat_map(|draft| {
            draft
                .opening
                .main
                .iter()
                .chain(&draft.opening.sideboard)
                .map(|(_, name)| name.as_str())
                .chain(
                    vellum_protocol::sideboard::MATCH_BASICS
                        .into_iter()
                        .filter(|_| draft.constraints.basic_land_deficit > 0),
                )
        })
}

impl FaceList {
    /// The faces of the cards `view` shows in the hands, on the stack and on the battlefield,
    /// in that order. A face may be listed more than once, and a card whose name the viewer
    /// does not know, such as one in an opponent's hand, lists none. Allocates nothing.
    pub fn in_view<'a>(&'a self, view: &'a PlayerView) -> impl Iterator<Item = FaceId> + 'a {
        [ZoneName::Hand, ZoneName::Stack, ZoneName::Battlefield]
            .into_iter()
            .flat_map(move |zone| {
                (view.objects.iter())
                    .filter(move |object| object.zone == zone)
                    .filter_map(|object| self.find_object_in_view(object, view))
            })
            .chain(sideboard_cards(view).filter_map(|name| self.find(name)))
    }
}
