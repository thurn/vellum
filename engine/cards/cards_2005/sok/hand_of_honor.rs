// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Honor {W}{W}
//! Creature — Human Samurai, 2/2
//!
//! Protection from black
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft b51543654efa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HandOfHonor
    .abilities(&[
        Ability::bushido(1),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
    ])
    .card();
