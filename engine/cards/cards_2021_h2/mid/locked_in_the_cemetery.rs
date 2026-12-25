// Generated from the card store by `just card header`: notes go below the end marker.
//! Locked in the Cemetery {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, if there are five or more cards in your graveyard, tap enchanted
//! creature.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread 91cdf123c7df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockedInTheCemetery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
