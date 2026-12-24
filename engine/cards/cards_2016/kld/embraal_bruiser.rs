// Generated from the card store by `just card header`: notes go below the end marker.
//! Embraal Bruiser {1}{B}
//! Creature — Human Warrior, 3/1
//!
//! This creature enters tapped.
//! This creature has menace as long as you control an artifact.
// End of the generated card header.
// Provisional (unread 2fa6be44efa5, rulings, ui): `just set debt` says what is left to settle.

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
