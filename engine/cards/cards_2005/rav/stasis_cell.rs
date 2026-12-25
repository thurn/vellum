// Generated from the card store by `just card header`: notes go below the end marker.
//! Stasis Cell {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! {3}{U}: Attach this Aura to target creature.
// End of the generated card header.
// Provisional (unread 729172010fa4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StasisCell
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::creature())
            .effect(&attach(this(), target())),
    ])
    .card();
