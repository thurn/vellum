//! What Oracle text says of the commanders a player owns, by the zones they are in.

use crate::effect::Objects;

/// "Put all commanders you own from the command zone and from your graveyard into your hand": what
/// returning [`crate::COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD`] to hand says. `None` for any other
/// cards.
pub(super) fn recovered(objects: Objects) -> Option<String> {
    (objects == crate::COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD).then(|| {
        "put all commanders you own from the command zone and from your graveyard into your hand"
            .to_owned()
    })
}

/// "A commander you own on the battlefield or in the command zone", one of
/// [`crate::COMMANDERS_IN_PLAY_OR_COMMAND_ZONE`]. `None` for any other cards.
pub(super) fn one_in_play_or_command_zone(objects: Objects) -> Option<String> {
    (objects == crate::COMMANDERS_IN_PLAY_OR_COMMAND_ZONE)
        .then(|| "a commander you own on the battlefield or in the command zone".to_owned())
}

/// "Your commander from the command zone", offered as a spell to cast
/// ([`crate::your_commander_in_command_zone`]). `None` for any other card.
pub(super) fn offered(card: Objects) -> Option<String> {
    (card == crate::your_commander_in_command_zone())
        .then(|| "your commander from the command zone".to_owned())
}
