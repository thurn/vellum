// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Champion {2}{W}{W}{W}
//! Creature — Avatar, 3/4
//!
//! Pay 1 life: Prevent the next 1 damage that would be dealt to this creature this turn.
// End of the generated card header.
// Provisional (unread 5cfe24a3322f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealChampion
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(1)]))
        .effect(&prevent_next_damage(Recipients::Permanents(this()), 1))])
    .card();
