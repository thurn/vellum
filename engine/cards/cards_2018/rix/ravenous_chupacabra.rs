// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Chupacabra {2}{B}{B}
//! Creature — Beast Horror, 2/2
//!
//! When this creature enters, destroy target creature an opponent controls.
// End of the generated card header.
// Provisional (unread e3804d112a95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousChupacabra
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
