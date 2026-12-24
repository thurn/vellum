// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Cruelty {B}{B}
//! Creature — Human Samurai, 2/2
//!
//! Protection from white
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 6ef8e4929539: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HandOfCruelty
    .abilities(&[
        Ability::bushido(1),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
    ])
    .card();
