// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Ranger {1}{G}
//! Creature — Snake Warrior Ranger, 2/1
//!
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 04947d8c199a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiRanger
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
    ])
    .card();
