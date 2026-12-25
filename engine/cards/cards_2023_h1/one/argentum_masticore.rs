// Generated from the card store by `just card header`: notes go below the end marker.
//! Argentum Masticore {5}
//! Artifact Creature — Phyrexian Masticore, 5/5
//!
//! First strike, protection from multicolored
//! At the beginning of your upkeep, sacrifice this creature unless you discard a card. When you
//! discard a card this way, destroy target nonland permanent an opponent controls with mana value
//! less than or equal to the mana value of the discarded card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgentumMasticore
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Discard).most(1),
            ),
            discard_cards(those()),
            if_else(
                Condition::Did,
                &reflexive_carrying_objects(Condition::Did, 2, &Objects::Those),
                &sacrifice(this()),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(&Amount::ManaValue(Objects::Carried)),
                },
            ])))
            .effect(&destroy(target())),
    ])
    .card();
