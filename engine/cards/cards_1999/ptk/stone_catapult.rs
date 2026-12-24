// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Catapult {4}{B}
//! Creature — Human Soldier, 1/2
//!
//! {T}: Destroy target tapped nonblack creature. Activate only during your turn, before attackers
//! are declared.
// End of the generated card header.
// Provisional (unread 034467d5f569, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneCatapult
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Tapped,
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
