// Generated from the card store by `just card header`: notes go below the end marker.
//! Padeem, Consul of Innovation {3}{U}
//! Legendary Creature — Vedalken Artificer, 1/4
//!
//! Artifacts you control have hexproof. (They can't be the targets of spells or abilities your
//! opponents control.)
//! At the beginning of your upkeep, if you control the artifact with the greatest mana value or
//! tied for the greatest mana value, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_ARTIFACTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
]));

/// False with no artifact of yours, even on a battlefield with no artifact at all.
const HAS_THE_GREATEST: Condition = exists(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
    Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::AtLeast,
        value: StatValue::Amount(&Amount::Greatest(
            Stat::ManaValue,
            &permanents(Filter::Types(Types::ARTIFACT)),
        )),
    },
])));

pub static CARD: CardDef = Printed::PadeemConsulOfInnovation
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: YOUR_ARTIFACTS,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&HAS_THE_GREATEST)
            .effect(&draw(you(), 1)),
    ])
    .card();
