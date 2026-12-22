// Generated from the card store by `just card header`: notes go below the end marker.
//! Pang Tong, "Young Phoenix" {1}{W}{W}
//! Legendary Creature — Human Advisor, 1/2
//!
//! {T}: Target creature gets +0/+2 until end of turn. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.
// Phase draft b45503466e1c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PangTongYoungPhoenix
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
