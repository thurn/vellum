// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Entity {1}{R}
//! Creature — Elemental, 1/1
//!
//! Haste
//! This creature enters with a +1/+1 counter on it for each other spell cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormEntity
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::OTHER_SPELLS_CAST_BY_ANYONE,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// A seed whose first coin flip is won.
    const WON_SEED: u64 = 0;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a spell taken by another player does not count itself")
                .interaction(&[Card::InvertPolarity])
                .seed(WON_SEED)
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain])
                .hand(P0, &[Card::InvertPolarity])
                .battlefield(P1, &[Card::Mountain, Card::Mountain])
                .hand(P1, &[Card::StormEntity])
                .actions(&[
                    THEM.casts(Card::StormEntity),
                    ME.casts(Card::InvertPolarity),
                    // Invert Polarity is the one other spell.
                    ME.controls(Card::StormEntity, 1),
                    ME.pt(Card::StormEntity, 2, 2),
                ]),
        ];
}
