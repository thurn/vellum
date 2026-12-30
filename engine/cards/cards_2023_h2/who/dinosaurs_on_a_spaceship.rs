// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinosaurs on a Spaceship {4}{R}{W}
//! Creature — Dinosaur, 7/7
//!
//! Vigilance, trample
//! Other Dinosaurs you control get +1/+1 and have vigilance and trample.
//! Suspend 4—{3}{R}{W}
//! Whenever a time counter is removed from this card while it's exiled, create a 2/2 red and white
//! Dinosaur creature token with flying and haste.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

static DINOSAUR: CardDef = Token::DinosaurTokenWr
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::DinosaursOnASpaceship
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::suspend(4, mana("{3}{R}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&create_tokens(you(), &DINOSAUR, 1)),
    ])
    .card()
    .creating(&[&DINOSAUR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
