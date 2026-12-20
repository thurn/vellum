// Generated from the card store by `just card header`: notes go below the end marker.
//! Devotee of Strength {2}{G}
//! Creature — Snake Wizard, 3/2
//!
//! {4}{G}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 02c6f812d95a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoteeOfStrength
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
