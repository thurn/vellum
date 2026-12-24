// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirst {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! At the beginning of your upkeep, sacrifice this Aura unless you pay {U}.
// End of the generated card header.
// Provisional (unread 931d270e0a33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Thirst
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            when_enters(&Effect::Tap(Objects::AttachedTo)),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::UntapInUntapStep(Objects::AttachedTo),
                when: When::Never,
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}"))),
        ])
        .card();
