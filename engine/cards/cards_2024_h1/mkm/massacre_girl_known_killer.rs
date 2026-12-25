// Generated from the card store by `just card header`: notes go below the end marker.
//! Massacre Girl, Known Killer {2}{B}{B}
//! Legendary Creature — Human Assassin, 4/4
//!
//! Menace
//! Creatures you control have wither. (They deal damage to creatures in the form of -1/-1
//! counters.)
//! Whenever a creature an opponent controls dies, if its toughness was less than 1, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const OPPOSING_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

/// "If its toughness was less than 1", as it last existed on the battlefield.
const ITS_TOUGHNESS_WAS_LESS_THAN_ONE: Condition = Condition::Compare(
    Amount::Toughness(Objects::TriggeredOn),
    Comparison::LessThan,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MassacreGirlKnownKiller
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::WITHER)],
        }),
        Ability::triggered(&OPPOSING_CREATURE_DIES)
            .only_if(&ITS_TOUGHNESS_WAS_LESS_THAN_ONE)
            .effect(&draw(you(), 1)),
    ])
    .card();
