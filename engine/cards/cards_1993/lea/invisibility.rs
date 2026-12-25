// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisibility {U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked except by Walls.
// End of the generated card header.
// Provisional (unread d38f22358b6d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Invisibility
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
        )),
    ])
    .card();
