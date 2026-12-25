// Generated from the card store by `just card header`: notes go below the end marker.
//! Balustrade Wurm {3}{G}{G}
//! Creature — Wurm, 5/5
//!
//! This spell can't be countered.
//! Trample, haste
//! Delirium — {2}{G}{G}: Return this card from your graveyard to the battlefield with a finality
//! counter on it. Activate only if there are four or more card types among cards in your graveyard
//! and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::BalustradeWurm
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}{G}{G}")))
            .as_a_sorcery()
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
