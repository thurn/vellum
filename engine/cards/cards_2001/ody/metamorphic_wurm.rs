// Generated from the card store by `just card header`: notes go below the end marker.
//! Metamorphic Wurm {3}{G}{G}
//! Creature — Elephant Wurm, 3/3
//!
//! Threshold — This creature gets +4/+4 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread f53fa451afcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetamorphicWurm
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(4, 4)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
