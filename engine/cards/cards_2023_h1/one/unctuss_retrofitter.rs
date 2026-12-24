// Generated from the card store by `just card header`: notes go below the end marker.
//! Unctus's Retrofitter {2}{U}
//! Creature — Phyrexian Artificer, 2/3
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature enters, up to one target artifact you control becomes an artifact creature
//! with base power and toughness 4/4 for as long as this creature remains on the battlefield.
// End of the generated card header.
// Provisional (unread 8ed450b73f55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnctussRetrofitter
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
    ])
    .card();
