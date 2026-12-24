// Generated from the card store by `just card header`: notes go below the end marker.
//! The Last Ride {B}
//! Legendary Artifact — Vehicle, 13/13
//!
//! The Last Ride gets -X/-X, where X is your life total.
//! {2}{B}, Pay 2 life: Draw a card.
//! Crew 2
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheLastRide
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Life(Players::You),
                &Amount::Life(Players::You),
                PtSigns::Minus,
            )],
        })
        .where_x(),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::Life(2)])).effect(&draw(you(), 1)),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
