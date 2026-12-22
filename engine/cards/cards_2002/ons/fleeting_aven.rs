// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Aven {1}{U}{U}
//! Creature — Bird Wizard, 2/2
//!
//! Flying
//! Whenever a player cycles a card, return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 851818ec2a27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&return_to_hand(this()))])
    .card();
