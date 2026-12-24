// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Cruelty {B}{B}
//! Creature — Human Samurai, 2/2
//!
//! Protection from white
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 6ef8e4929539, rulings, ui): `just set debt` says what is left to settle.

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
