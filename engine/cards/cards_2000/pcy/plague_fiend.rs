// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Fiend {1}{B}
//! Creature — Insect, 1/1
//!
//! Whenever this creature deals combat damage to a creature, destroy that creature unless its
//! controller pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueFiend
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&unless(
            &destroy(that_card()),
            controller_of(that_card()),
            Cost::mana(mana("{2}")),
        )),
    ])
    .card();
