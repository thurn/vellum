// Generated from the card store by `just card header`: notes go below the end marker.
//! Shackles {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! {W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread fcae67f9fb1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shackles
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(this())),
    ])
    .card();
