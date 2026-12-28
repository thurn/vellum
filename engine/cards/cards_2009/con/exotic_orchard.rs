// Generated from the card store by `just card header`: notes go below the end marker.
//! Exotic Orchard
//! Land
//!
//! {T}: Add one mana of any color that a land an opponent controls could produce.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_AN_OPPONENT_CONTROLS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::EachOpponent),
]);
static TERMS: [Term; 1] = [Term::colors_could_produce(&LAND_AN_OPPONENT_CONTROLS)];

pub static CARD: CardDef = Printed::ExoticOrchard
    .abilities(&[Ability::mana_of(Cost::TAP, &TERMS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exotic Orchard makes white from a Crucible with no counters")
                .interaction(&[Card::CrucibleOfTheSpiritDragon])
                .battlefield(P0, &[Card::ExoticOrchard])
                .battlefield(P1, &[Card::CrucibleOfTheSpiritDragon, Card::Swamp])
                .hand(P0, &[Prop::Artifact])
                .actions(&[
                    ME.casts(Prop::Artifact),
                    Resolve,
                    ME.controls(Prop::Artifact, 1),
                    ME.tapped(Card::ExoticOrchard, 1),
                ]),
        ];
}
