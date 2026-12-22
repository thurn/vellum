// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumb and Get It {W}
//! Instant
//!
//! Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a
//! Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You
//! gain 3 life.")
//! Target creature you control gets +2/+2 until end of turn. If the gift was promised, that
//! creature also gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, GIFT_A_FOOD};

pub static CARD: CardDef = Printed::CrumbAndGetIt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_FOOD),
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FOOD]);
