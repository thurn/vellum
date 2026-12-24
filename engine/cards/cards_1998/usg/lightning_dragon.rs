// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Dragon {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread d5cf66e196e2, rulings, ui): `just set debt` says what is left to settle.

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
