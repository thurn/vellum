// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneclub Berserker {3}{R}
//! Creature — Goblin Berserker, 2/4
//!
//! This creature gets +2/+0 for each other Goblin you control.
// End of the generated card header.
// Provisional (unread bdbb16f7280d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneclubBerserker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ])))),
            ),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
