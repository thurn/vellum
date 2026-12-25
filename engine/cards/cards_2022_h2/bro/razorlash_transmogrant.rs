// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorlash Transmogrant {2}
//! Artifact Creature — Zombie, 3/1
//!
//! This creature can't block.
//! {4}{B}{B}: Return this card from your graveyard to the battlefield with a +1/+1 counter on it.
//! This ability costs {4} less to activate if an opponent controls four or more nonbasic lands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "An opponent controls four or more nonbasic lands": one opponent alone, so
/// the count is the largest among them.
const FOUR_NONBASIC: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            Filter::Whose(&Players::You),
        ]))),
    ),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::RazorlashTransmogrant
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{4}{B}{B}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }))
            .costs_less_mana_if(&ActivationReduction {
                mana: mana("{4}"),
                condition: FOUR_NONBASIC,
            }),
    ])
    .card();
