// Generated from the card store by `just card header`: notes go below the end marker.
//! River of Tears
//! Land
//!
//! {T}: Add {U}. If you played a land this turn, add {B} instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYED_A_LAND: Condition = Condition::PlayedLandThisTurn;

pub static CARD: CardDef = Printed::RiverOfTears
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[
            Term::counted(
                ManaColor::Blue,
                Amount::If {
                    condition: &PLAYED_A_LAND,
                    then: &Amount::Fixed(0),
                    otherwise: &Amount::Fixed(1),
                },
            ),
            Term::counted(
                ManaColor::Black,
                Amount::If {
                    condition: &PLAYED_A_LAND,
                    then: &Amount::Fixed(1),
                    otherwise: &Amount::Fixed(0),
                },
            ),
        ],
    )])
    .card();
