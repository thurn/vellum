// Generated from the card store by `just card header`: notes go below the end marker.
//! Kashi-Tribe Reaver {3}{G}
//! Creature — Snake Warrior, 3/2
//!
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 9225a1757ff8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KashiTribeReaver
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
    ])
    .card();
