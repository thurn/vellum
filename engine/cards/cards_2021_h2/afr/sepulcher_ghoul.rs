// Generated from the card store by `just card header`: notes go below the end marker.
//! Sepulcher Ghoul {1}{B}
//! Creature — Zombie, 2/1
//!
//! Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once each
//! turn.
// End of the generated card header.
// Provisional (unread 1bbf2b81d397, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SepulcherGhoul
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
