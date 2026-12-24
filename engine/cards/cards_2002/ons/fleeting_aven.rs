// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Aven {1}{U}{U}
//! Creature — Bird Wizard, 2/2
//!
//! Flying
//! Whenever a player cycles a card, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 851818ec2a27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&return_to_hand(this()))])
    .card();
