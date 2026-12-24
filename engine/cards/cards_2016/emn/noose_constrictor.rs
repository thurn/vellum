// Generated from the card store by `just card header`: notes go below the end marker.
//! Noose Constrictor {1}{G}
//! Creature — Snake, 2/2
//!
//! Reach
//! Discard a card: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread a94de01b2bdc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NooseConstrictor
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
