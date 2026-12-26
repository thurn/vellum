// Generated from the card store by `just card header`: notes go below the end marker.
//! Leafkin Druid {1}{G}
//! Creature — Elemental Druid, 0/3
//!
//! {T}: Add {G}. If you control four or more creatures, add {G}{G} instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::LeafkinDruid
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::If {
                condition: &FOUR_CREATURES,
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(1),
            },
        )],
    )])
    .card();
