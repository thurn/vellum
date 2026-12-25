// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavakin Brawler {3}{R}
//! Creature — Elemental Warrior, 2/4
//!
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each Elemental you control.
// End of the generated card header.
// Provisional (unread 8e817edd2980, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavakinBrawler
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elemental),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
