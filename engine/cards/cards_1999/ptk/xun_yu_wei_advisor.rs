// Generated from the card store by `just card header`: notes go below the end marker.
//! Xun Yu, Wei Advisor {1}{B}{B}
//! Legendary Creature — Human Advisor, 1/1
//!
//! {T}: Target creature you control gets +2/+0 until end of turn. Activate only during your turn,
//! before attackers are declared.
// End of the generated card header.
// Provisional (unread 409cacd2e7ae, rulings, ui): `just set debt` says what is left to settle.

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
