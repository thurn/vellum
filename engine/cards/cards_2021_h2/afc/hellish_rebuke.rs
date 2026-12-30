// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellish Rebuke {2}{B}
//! Instant
//!
//! Until end of turn, permanents your opponents control gain "When this permanent deals damage to
//! the player who cast Hellish Rebuke, sacrifice this permanent. You lose 2 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellishRebuke
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Whose(&Players::EachOpponent)),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_THE_CASTER)
        .effect(&sequence(&[sacrifice(this()), lose_life(you(), 2)]))])
    .wordings(&[Wording::of(0).with_duration_first()])
    .card();
