// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation Prowler {1}{B}
//! Creature — Wolf, 2/2
//!
//! Pay 2 life: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 831bd654b9ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesolationProwler
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
