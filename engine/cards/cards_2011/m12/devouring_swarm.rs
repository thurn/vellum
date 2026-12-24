// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Swarm {1}{B}{B}
//! Creature — Insect, 2/1
//!
//! Flying
//! Sacrifice a creature: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 044f2330ab08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevouringSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
