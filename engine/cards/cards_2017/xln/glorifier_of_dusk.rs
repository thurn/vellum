// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorifier of Dusk {3}{W}{W}
//! Creature — Vampire Soldier, 4/4
//!
//! Pay 2 life: This creature gains flying until end of turn.
//! Pay 2 life: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread e8793e3c80db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlorifierOfDusk
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
