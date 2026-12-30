//! The commanders a player owns, wherever an effect looks for them.

use crate::effect::build::{choose, exists, permanents, return_to_hand, sequence};
use crate::{Condition, Effect, Filter, Objects, Players, Prompt, Purpose, Zone};

/// "Your commander" in the command zone, as Command Beacon's "Put your commander into your hand
/// from the command zone" names it: the cards in the command zone that are commanders you own
/// (see CR 903.3d). A commander anywhere else is not among them.
pub const fn your_commander_in_command_zone() -> Objects {
    Objects::All {
        zone: Zone::Command,
        filter: Filter::YOUR_COMMANDER_CARD,
    }
}

/// "Put your commander into your hand from the command zone", as Command Beacon says. A player
/// with two commanders there puts one of them ([CR 702.124e]): "If an effect causes you to
/// perform an action on your commander and it could affect both, you choose which it refers to
/// at the time the effect is applied."
///
/// [CR 702.124e]: https://yawgatog.com/resources/magic-rules/#R702124e
pub const PUT_YOUR_COMMANDER_INTO_YOUR_HAND: Effect = sequence(&[
    choose(
        Players::You,
        your_commander_in_command_zone(),
        Prompt::new(Purpose::Choose).most(1),
    ),
    return_to_hand(Objects::Those),
]);

/// "If you control your commander", as lieutenant abilities ask: whether a permanent you
/// control is a commander you own (see CR 903.3d). One of two commanders is enough
/// ([CR 702.124e]): "If an effect refers to your commander while you have two commanders, it
/// refers to either one."
///
/// [CR 702.124e]: https://yawgatog.com/resources/magic-rules/#R702124e
pub const YOU_CONTROL_YOUR_COMMANDER: Condition = exists(&permanents(YOUR_COMMANDER));

/// The permanents [`YOU_CONTROL_YOUR_COMMANDER`] looks for: commanders you own and control.
pub const YOUR_COMMANDER: Filter = Filter::All(&[
    Filter::Commander,
    Filter::Owned(&Players::You),
    Filter::Whose(&Players::You),
]);

const IN_COMMAND_ZONE: Objects = your_commander_in_command_zone();
const ON_BATTLEFIELD: Objects = permanents(Filter::YOUR_COMMANDER_CARD);

/// "All commanders you own from the command zone and from your graveyard", both partners included
/// ([CR 903.3]). Returned to hand, each one may go to the command zone instead ([CR 903.9b]).
/// Campfire.
///
/// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
/// [CR 903.9b]: https://yawgatog.com/resources/magic-rules/#R9039b
pub const COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD: Objects = Objects::And(
    &IN_COMMAND_ZONE,
    &Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::YOUR_COMMANDER_CARD,
    },
);

/// "A commander you own on the battlefield or in the command zone", whoever controls it on the
/// battlefield. A commander on the stack or in a hand, a graveyard, exile or a library is not among
/// them, which is what tells this from [`crate::Amount::GreatestCommanderManaValue`]. Visions of
/// Glory.
pub const COMMANDERS_IN_PLAY_OR_COMMAND_ZONE: Objects =
    Objects::And(&ON_BATTLEFIELD, &IN_COMMAND_ZONE);
