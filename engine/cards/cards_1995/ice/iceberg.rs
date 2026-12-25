// Generated from the card store by `just card header`: notes go below the end marker.
//! Iceberg {X}{U}{U}
//! Enchantment
//!
//! This enchantment enters with X ice counters on it.
//! {3}: Put an ice counter on this enchantment.
//! Remove an ice counter from this enchantment: Add {C}.
// End of the generated card header.
// Provisional (unread 4735b29dd37a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Iceberg
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Ice,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&add_counters(
            this(),
            CounterKind::Ice,
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Ice)]),
            ManaSet::one(ManaColor::Colorless),
        ),
    ])
    .card();
