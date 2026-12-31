// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaotic Strike {1}{R}
//! Instant
//!
//! Cast this spell only during combat after blockers are declared.
//! Flip a coin. If you win the flip, target creature gets +1/+1 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaoticStrike
    .cast_only_if(&during(None, TurnPoint::AfterBlockersDeclared))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            flip_coin(you()),
            if_then(
                if_you_win_the_flip(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();
