// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Findbroker {B}{B}{G}{G}
//! Creature — Elf Shaman, 3/4
//!
//! When this creature enters, return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 001a6b75599d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariFindbroker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
