// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Spider {3}{G}
//! Creature — Spider, 2/2
//!
//! Whenever this creature blocks, it gets +1/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 6dec768c1823, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootSpider
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
