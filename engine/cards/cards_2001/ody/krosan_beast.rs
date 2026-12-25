// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Beast {3}{G}
//! Creature — Squirrel Beast, 1/1
//!
//! Threshold — This creature gets +7/+7 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 09c23692fa8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanBeast
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(7, 7)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
