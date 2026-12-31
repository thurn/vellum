// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Avenger {1}{G}{G}
//! Creature — Treefolk, 1+*/1+*
//!
//! Gaea's Avenger's power and toughness are each equal to 1 plus the number of artifacts your
//! opponents control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasAvenger
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Plus(
                1,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
            ),
            &Amount::Plus(
                1,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
            ),
        )],
    })])
    .card();
