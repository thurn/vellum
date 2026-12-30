// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Charmer {2}{W}
//! Creature — Human Rebel, 2/2
//!
//! Whenever this creature deals combat damage to a creature, you gain 2 life unless that creature's
//! controller pays {2}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulCharmer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&unless(
            &gain_life(you(), 2),
            controller_of(that_card()),
            Cost::mana(mana("{2}")),
        )),
    ])
    .card();
