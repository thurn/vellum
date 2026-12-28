// Generated from the card store by `just card header`: notes go below the end marker.
//! Saffi Eriksdotter {G}{W}
//! Legendary Creature — Human Scout, 2/2
//!
//! Sacrifice Saffi Eriksdotter: When target creature is put into your graveyard this turn, return
//! that card to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaffiEriksdotter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&return_to_battlefield(that_card())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
