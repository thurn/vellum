// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Trilobite {X}{X}
//! Creature — Trilobite, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! Remove a +1/+1 counter from this creature: Add {C}{C}. Spend this mana only to activate
//! abilities.
//! {1}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 5e148b5a7e10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticTrilobite
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]),
            ManaSet::of(ManaColor::Colorless, 2),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[]),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
