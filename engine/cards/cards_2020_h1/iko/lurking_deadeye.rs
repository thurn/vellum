// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Deadeye {3}{B}
//! Creature — Human Assassin, 4/2
//!
//! Flash
//! When this creature enters, destroy target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread d458909550fe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingDeadeye
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&destroy(target()))])
    .card();
