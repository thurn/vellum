// Generated from the card store by `just card header`: notes go below the end marker.
//! Marvin, Murderous Mimic {2}
//! Legendary Artifact Creature — Toy, 2/2
//!
//! Marvin has all activated abilities of creatures you control that don't have the same name as
//! this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Creatures you control, but none with this creature's name.
static LENT: Lent = Lent {
    from: LentFrom::Battlefield(Filter::All(&[
        Filter::Types(Types::CREATURE),
        yours(),
        Filter::Not(&Filter::SameNameAs(&Objects::This)),
    ])),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::MarvinMurderousMimic
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::Lend(&LENT)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
