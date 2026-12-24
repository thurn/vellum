// Generated from the card store by `just card header`: notes go below the end marker.
//! River's Rebuke {4}{U}{U}
//! Sorcery
//!
//! Return all nonland permanents target player controls to their owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiversRebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&return_to_hand(permanents_controlled_by(
            &target_player(),
            Filter::Not(&Filter::Types(Types::LAND)),
        )))])
    .card();
