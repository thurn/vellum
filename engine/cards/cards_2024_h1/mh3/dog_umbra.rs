// Generated from the card store by `just card header`: notes go below the end marker.
//! Dog Umbra {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! As long as another player controls enchanted creature, it can't attack or block. Otherwise, this
//! Aura has umbra armor. (If enchanted creature would be destroyed, instead remove all damage from
//! it and destroy this Aura.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchanted creature can't attack or block."
static CANT_ATTACK_OR_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackOrBlock(Objects::AttachedTo),
    when: When::Never,
};

/// "You control enchanted creature", which each half of the second sentence reads.
const YOU_CONTROL_IT: Condition = Condition::Is(Objects::AttachedTo, yours());

pub static CARD: CardDef = Printed::DogUmbra
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&CANT_ATTACK_OR_BLOCK).only_if(&Condition::Not(&YOU_CONTROL_IT)),
        Ability::umbra_armor().only_if(&YOU_CONTROL_IT),
    ])
    .card();
