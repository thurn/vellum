// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirtar's Desire {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! Threshold — Enchanted creature can't block as long as there are seven or more cards in your
//! graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::KirtarsDesire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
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
        .only_if(&THRESHOLD),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
