// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobble {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature can't attack.
//! Enchanted creature can't block if it's black.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK_HOST: Condition = Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::BLACK));

pub static CARD: CardDef = Printed::Hobble
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS).effect(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&BLACK_HOST),
    ])
    .card();
