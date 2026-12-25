// Generated from the card store by `just card header`: notes go below the end marker.
//! Fylgja {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! This Aura enters with four healing counters on it.
//! Remove a healing counter from this Aura: Prevent the next 1 damage that would be dealt to
//! enchanted creature this turn.
//! {2}{W}: Put a healing counter on this Aura.
// End of the generated card header.
// Provisional (unread 57dbbfc44ad6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fylgja
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Healing,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Healing)])).effect(
            &prevent_next_damage(Recipients::Permanents(Objects::AttachedTo), 1),
        ),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&add_counters(
            this(),
            CounterKind::Healing,
            1,
        )),
    ])
    .card();
