// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilence Rats {2}{B}
//! Creature — Rat, */3
//!
//! Pestilence Rats's power is equal to the number of other Rats on the battlefield. (For example,
//! as long as there are two other Rats on the battlefield, Pestilence Rats's power and toughness
//! are 2/3.)
// End of the generated card header.
// Provisional (unread 250270339d2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilenceRats
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&Objects::Other(&permanents(
            Filter::All(&[
                Filter::Subtype(Subtype::Rat),
                Filter::InZone(Zone::Battlefield),
            ]),
        ))))],
    })])
    .card();
