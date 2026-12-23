// Generated from the card store by `just card header`: notes go below the end marker.
//! Long River's Pull {U}{U}
//! Instant
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Counter target creature spell. If the gift was promised, instead counter target spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::LongRiversPull
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Spell, creature()).unless_paid(CastingKind::Gift),
            TargetSpec::spell().if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &counter(nth_target(1)),
                &counter(target()),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
