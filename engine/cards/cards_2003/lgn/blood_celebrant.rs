// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Celebrant {B}
//! Creature — Human Cleric, 1/1
//!
//! {B}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodCelebrant
    .abilities(&[Ability::mana(
        Cost::of(mana("{B}"), &[CostPart::Life(1)]),
        ManaSet::any_color(1),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CELEBRANT: &str = Card::BloodCelebrant;

    pub const SCENARIOS: &[Scenario] = &[
        // The cost has no {T}, so it works the turn the creature arrives and more than once.
        Scenario::new("each activation costs a black mana and 1 life")
            .battlefield(P0, &[CELEBRANT, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(CELEBRANT, 0),
                ME.chooses_color(Colors::RED),
                ME.activates(CELEBRANT, 0),
                ME.chooses_color(Colors::GREEN),
                stack(0),
                ME.mana(ManaColor::Red, 1),
                ME.mana(ManaColor::Green, 1),
                ME.life(18),
            ]),
    ];
}
