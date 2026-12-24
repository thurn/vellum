// Generated from the card store by `just card header`: notes go below the end marker.
//! Melancholy {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! At the beginning of your upkeep, sacrifice this Aura unless you pay {B}.
// End of the generated card header.
// Phase draft 6571bac0030e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Melancholy
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            when_enters(&Effect::Tap(Objects::AttachedTo)),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::UntapInUntapStep(Objects::AttachedTo),
                when: When::Never,
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}"))),
        ])
        .card();
