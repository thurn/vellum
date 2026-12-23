// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Dragon {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft d5cf66e196e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::echo(mana("{2}{R}{R}")),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
