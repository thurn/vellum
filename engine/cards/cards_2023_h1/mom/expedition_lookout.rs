// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedition Lookout {1}{U}
//! Creature — Merfolk Rogue, 2/3
//!
//! Defender
//! As long as an opponent has eight or more cards in their graveyard, this creature can attack as
//! though it didn't have defender and it can't be blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpeditionLookout
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
