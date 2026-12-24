// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen Hawker {U}
//! Creature — Octopus Advisor, 1/1
//!
//! {T}: Add {C}{U}. Spend this mana only to activate abilities.
// End of the generated card header.
// Provisional (unread 171e71fffd50, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenHawker
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[
            Term::of(ManaColor::Colorless, 1),
            Term::one(ManaColor::Blue),
        ],
    )
    .spent_only(&ManaRestriction {
        cast: Filter::AnyOf(&[]),
        from: ZoneSet::ALL,
        also: AlsoPays::AbilitiesOfSources(&Filter::Any),
        rider: None,
    })])
    .card();
