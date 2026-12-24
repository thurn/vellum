// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Aristocrat {2}{B}
//! Creature — Vampire Rogue Noble, 2/2
//!
//! Sacrifice a creature: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 560ca3841fdb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireAristocrat
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
