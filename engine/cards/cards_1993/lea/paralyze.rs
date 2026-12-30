// Generated from the card store by `just card header`: notes go below the end marker.
//! Paralyze {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! At the beginning of the upkeep of enchanted creature's controller, that player may pay {4}. If
//! the player does, untap the creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Paralyze
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may_pay(that_player(), ManaCost::generic(4)),
            if_then(Condition::Did, &Effect::Untap(Objects::AttachedTo)),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
