// Generated from the card store by `just card header`: notes go below the end marker.
//! Axebane Guardian {2}{G}
//! Creature — Human Druid, 0/3
//!
//! Defender
//! {T}: Add X mana in any combination of colors, where X is the number of creatures you control
//! with defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxebaneGuardian
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[CostPart::TAP]),
        &[Term::any_combination(Amount::Count(&permanents(
            Filter::All(&[creature(), yours(), Filter::Keywords(Keywords::DEFENDER)]),
        )))],
    )])
    .card();
