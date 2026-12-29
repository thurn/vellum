// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost of Ramirez DePietro {2}{U}
//! Legendary Creature — Spirit Pirate, 2/3
//!
//! Ghost of Ramirez DePietro can't be blocked by creatures with toughness 3 or greater.
//! Whenever Ghost of Ramirez DePietro deals combat damage to a player, choose up to one target card
//! in a graveyard that was discarded or put there from a library this turn. Put that card into its
//! owner's hand.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostOfRamirezDepietro
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&toughness_at_least(3)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::GraveArrival(GraveArrival::DiscardedOrFromLibrary),
            ))
            .effect(&return_to_hand(target())),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
