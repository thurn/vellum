// Generated from the card store by `just card header`: notes go below the end marker.
//! Cao Cao, Lord of Wei {3}{B}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! {T}: Target opponent discards two cards. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Phase draft 905b3bca060b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaoCaoLordOfWei
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 2))])
    .card();
