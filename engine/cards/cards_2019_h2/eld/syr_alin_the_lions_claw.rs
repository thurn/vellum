// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Alin, the Lion's Claw {3}{W}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Whenever Syr Alin attacks, other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyrAlinTheLionsClaw
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
