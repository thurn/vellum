// Generated from the card store by `just card header`: notes go below the end marker.
//! Heaped Harvest {2}{G}
//! Artifact — Food
//!
//! When this artifact enters and when you sacrifice it, you may search your library for a basic
//! land card, put it onto the battlefield tapped, then shuffle.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SACRIFICED: Trigger = Trigger::sacrifices(Players::You, Subject::This);

pub static CARD: CardDef = Printed::HeapedHarvest
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&SACRIFICED) }).effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
