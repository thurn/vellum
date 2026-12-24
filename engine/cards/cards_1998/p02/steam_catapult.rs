// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Catapult {3}{W}{W}
//! Creature — Human Soldier, 2/3
//!
//! {T}: Destroy target tapped creature. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Provisional (unread a4388fc2a42b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamCatapult
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
