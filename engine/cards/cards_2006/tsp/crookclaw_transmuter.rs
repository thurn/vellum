// Generated from the card store by `just card header`: notes go below the end marker.
//! Crookclaw Transmuter {3}{U}
//! Creature — Bird Wizard, 3/1
//!
//! Flash
//! Flying
//! When this creature enters, switch target creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 86f45e5f87fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrookclawTransmuter
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        ))])
    .card();
