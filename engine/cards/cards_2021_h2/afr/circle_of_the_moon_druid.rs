// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of the Moon Druid {2}{G}
//! Creature — Human Elf Druid, 2/4
//!
//! Bear Form — During your turn, this creature is a Bear with base power and toughness 4/2. (It
//! loses all other creature types.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAR_FORM: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: Some(Condition::TurnOf(Players::You)),
    modifications: &[
        Modification::SetSubtype(Subtype::Bear),
        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
    ],
};

pub static CARD: CardDef = Printed::CircleOfTheMoonDruid
    .abilities(&[Ability::static_ability(&BEAR_FORM)])
    .flavor_words(&[FlavorWord::new(0, "Bear Form")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
