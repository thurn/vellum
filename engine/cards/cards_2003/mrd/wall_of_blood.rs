// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Blood {2}{B}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! Pay 1 life: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread e145f2d87122, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBlood
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
