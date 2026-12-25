// Generated from the card store by `just card header`: notes go below the end marker.
//! Upriser Renegade {1}{R}
//! Creature — Human Samurai, 1/3
//!
//! This creature gets +2/+0 for each other modified creature you control. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread bc12ed7b3bb7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UpriserRenegade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Modified,
                ])))),
            ),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
