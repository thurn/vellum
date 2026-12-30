// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Arsonist {3}{R}
//! Creature — Vampire, 3/2
//!
//! When this creature enters, destroy up to X target artifacts without mana abilities, where X is
//! the number of Vampires you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VAMPIRES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Vampire),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::MidnightArsonist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_amount(
            &VAMPIRES,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::HasManaAbility),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
