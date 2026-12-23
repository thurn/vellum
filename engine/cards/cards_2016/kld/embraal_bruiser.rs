// Generated from the card store by `just card header`: notes go below the end marker.
//! Embraal Bruiser {1}{B}
//! Creature — Human Warrior, 3/1
//!
//! This creature enters tapped.
//! This creature has menace as long as you control an artifact.
// End of the generated card header.
// Phase draft 2fa6be44efa5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbraalBruiser
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
