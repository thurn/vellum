// Generated from the card store by `just card header`: notes go below the end marker.
//! Security Bypass {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is attacking alone, it can't be blocked.
//! Enchanted creature has "Whenever this creature deals combat damage to a player, it connives."
//! (Its controller draws a card, then discards a card. If they discarded a nonland card, they put a
//! +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING_ALONE: Condition = Condition::All(&[
    Condition::Is(Objects::AttachedTo, Filter::Attacking),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking]))),
        Comparison::Equal,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::SecurityBypass
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&ATTACKING_ALONE),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&connives(this())),
    ])
    .card();
