// Generated from the card store by `just card header`: notes go below the end marker.
//! King's Assassin {1}{B}{B}
//! Creature — Human Assassin, 1/1
//!
//! {T}: Destroy target tapped creature. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Phase draft 8f64c6e8fd8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingsAssassin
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
