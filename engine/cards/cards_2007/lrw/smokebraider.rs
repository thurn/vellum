// Generated from the card store by `just card header`: notes go below the end marker.
//! Smokebraider {1}{R}
//! Creature — Elemental Shaman, 1/1
//!
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or
//! activate abilities of Elementals.
// End of the generated card header.
// Provisional (unread 800b8405432f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smokebraider
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::each_of(
            (1 << ManaColor::White.index())
                | (1 << ManaColor::Blue.index())
                | (1 << ManaColor::Black.index())
                | (1 << ManaColor::Red.index())
                | (1 << ManaColor::Green.index()),
            2,
        )],
    )
    .spent_only(&ManaRestriction {
        cast: Filter::Subtype(Subtype::Elemental),
        from: ZoneSet::ALL,
        also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Elemental)),
        rider: None,
    })])
    .card();
