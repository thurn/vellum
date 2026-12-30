// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Charmer {2}{B}
//! Creature — Worm Mercenary, 2/2
//!
//! Whenever this creature deals combat damage to a creature, that creature's controller loses 2
//! life unless they pay {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathCharmer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&unless(
            &Effect::LoseLife {
                player: controller_of(that_card()),
                amount: Amount::Fixed(2),
            },
            controller_of(that_card()),
            Cost::mana(mana("{2}")),
        )),
    ])
    .card();
