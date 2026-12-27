// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Castigator {1}{W}
//! Creature — Kor Wizard Ally, 3/1
//!
//! This creature can't be blocked by Eldrazi Scions.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorCastigator
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::All(&[
            Filter::Subtype(Subtype::Scion),
            Filter::Subtype(Subtype::Eldrazi),
        ])),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("An Eldrazi that isn't a Scion can block it")
            .battlefield(P0, &[Card::KorCastigator])
            .battlefield(P1, &[Card::DeathlessBehemoth])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .interaction(&[Card::DeathlessBehemoth])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::KorCastigator),
                THEM.chooses(DecisionKind::Blocker, Card::DeathlessBehemoth),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Card::KorCastigator, 1),
            ])];
}
