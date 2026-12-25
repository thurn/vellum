// Generated from the card store by `just card header`: notes go below the end marker.
//! Gastal Thrillroller {2}{R}
//! Artifact — Vehicle, 4/2
//!
//! Trample, haste
//! When this Vehicle enters, it becomes an artifact creature until end of turn.
//! Crew 2
//! {2}{R}, Discard a card: Return this card from your graveyard to the battlefield with a finality
//! counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GastalThrillroller
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        when_enters(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard(Filter::Any)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
