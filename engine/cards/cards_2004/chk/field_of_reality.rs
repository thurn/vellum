// Generated from the card store by `just card header`: notes go below the end marker.
//! Field of Reality {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked by Spirits.
//! {1}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 14cf23532984, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieldOfReality
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Spirit)),
        )),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
