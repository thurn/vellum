// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallen Ferromancer {3}{R}
//! Creature — Phyrexian Human Shaman, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {1}{R}, {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread ca52e24f4808, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallenFerromancer
    .keywords(Keywords::INFECT)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
