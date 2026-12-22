// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Catapult {3}{W}{W}
//! Creature — Human Soldier, 2/3
//!
//! {T}: Destroy target tapped creature. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Phase draft a4388fc2a42b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
