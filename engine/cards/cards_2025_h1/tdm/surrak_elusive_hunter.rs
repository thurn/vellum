// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrak, Elusive Hunter {2}{G}
//! Legendary Creature — Human Warrior, 4/3
//!
//! This spell can't be countered.
//! Trample
//! Whenever a creature you control or a creature spell you control becomes the target of a spell or
//! ability an opponent controls, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature you control or a creature spell you control".
const CREATURE_OR_CREATURE_SPELL: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Battlefield),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[
        Filter::InZone(Zone::Stack),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
]);

pub static CARD: CardDef = Printed::SurrakElusiveHunter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::BecomesTarget,
                vellum_card::Subject::A(CREATURE_OR_CREATURE_SPELL),
            )
            .whose(Players::EachOpponent),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
