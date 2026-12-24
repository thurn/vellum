// Generated from the card store by `just card header`: notes go below the end marker.
//! Cao Cao, Lord of Wei {3}{B}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! {T}: Target opponent discards two cards. Activate only during your turn, before attackers are
//! declared.
// End of the generated card header.
// Provisional (unread 905b3bca060b, rulings, ui): `just set debt` says what is left to settle.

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
