// Generated from the card store by `just card header`: notes go below the end marker.
//! Meldweb Strider {4}{U}
//! Artifact — Vehicle, 5/5
//!
//! Vigilance
//! This Vehicle enters with an oil counter on it.
//! Remove an oil counter from this Vehicle: It becomes an artifact creature until end of turn.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeldwebStrider
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Oil)])).effect(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(3),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
