// Generated from the card store by `just card header`: notes go below the end marker.
//! Riot Ringleader {2}{R}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, Human creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread acd5e011556d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiotRingleader
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Human),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
