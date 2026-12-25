// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmerizing Dose {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature, then proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread 227055e582cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesmerizingDose
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            Effect::Proliferate,
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Then]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
