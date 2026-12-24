// Generated from the card store by `just card header`: notes go below the end marker.
//! Billowing Shriekmass {3}{B}
//! Creature — Spirit, 2/3
//!
//! Flying
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! Threshold — This creature gets +2/+1 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BillowingShriekmass
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();

