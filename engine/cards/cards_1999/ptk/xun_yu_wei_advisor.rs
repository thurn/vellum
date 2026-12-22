// Generated from the card store by `just card header`: notes go below the end marker.
//! Xun Yu, Wei Advisor {1}{B}{B}
//! Legendary Creature — Human Advisor, 1/1
//!
//! {T}: Target creature you control gets +2/+0 until end of turn. Activate only during your turn,
//! before attackers are declared.
// End of the generated card header.
// Phase draft 409cacd2e7ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XunYuWeiAdvisor
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
