// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Slagheap
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a storage counter on this land.
//! {1}, Remove X storage counters from this land: Add X mana in any combination of {B} and/or {R}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenSlagheap
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Storage,
            1,
        )),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::remove_x(CounterKind::Storage)]),
            &[Term::counted_each_of(
                (1 << ManaColor::Black.index()) | (1 << ManaColor::Red.index()),
                Amount::X,
            )],
        ),
    ])
    .card();
