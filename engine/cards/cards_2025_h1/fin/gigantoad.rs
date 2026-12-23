// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantoad {3}{G}
//! Creature — Frog, 4/4
//!
//! As long as you control seven or more lands, this creature gets +2/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::Gigantoad
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            LANDS,
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
