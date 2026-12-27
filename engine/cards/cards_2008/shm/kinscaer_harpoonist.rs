// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinscaer Harpoonist {3}{U}
//! Creature — Kithkin Soldier, 2/2
//!
//! Flying
//! Whenever this creature attacks, you may have target creature lose flying until end of turn.
// End of the generated card header.
// Provisional (unread f04cc09a33d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinscaerHarpoonist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
