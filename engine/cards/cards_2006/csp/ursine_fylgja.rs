// Generated from the card store by `just card header`: notes go below the end marker.
//! Ursine Fylgja {4}{W}
//! Creature — Spirit Bear, 3/3
//!
//! This creature enters with four healing counters on it.
//! Remove a healing counter from this creature: Prevent the next 1 damage that would be dealt to
//! this creature this turn.
//! {2}{W}: Put a healing counter on this creature.
// End of the generated card header.
// Provisional (unread 66b0dfcf7226, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrsineFylgja
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Healing,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Healing)]))
            .effect(&prevent_next_damage(Recipients::Permanents(this()), 1)),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&add_counters(
            this(),
            CounterKind::Healing,
            1,
        )),
    ])
    .card();
