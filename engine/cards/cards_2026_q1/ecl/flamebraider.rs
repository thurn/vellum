// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamebraider {1}{R}
//! Creature — Elemental Bard, 2/2
//!
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or
//! activate abilities of Elemental sources.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flamebraider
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
        also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Elemental)),
        rider: None,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
