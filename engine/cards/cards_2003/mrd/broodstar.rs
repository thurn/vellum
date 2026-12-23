// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodstar {8}{U}{U}
//! Creature — Beast, */*
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! Broodstar's power and toughness are each equal to the number of artifacts you control.
// End of the generated card header.
// Phase draft 5f984aed24c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Broodstar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
    ])
    .card();
