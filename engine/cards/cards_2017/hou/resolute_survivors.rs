// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Survivors {1}{R}{W}
//! Creature — Human Warrior, 3/3
//!
//! You may exert this creature as it attacks. (It won't untap during your next untap step.)
//! Whenever you exert a creature, this creature deals 1 damage to each opponent and you gain 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoluteSurvivors
    .abilities(&[
        Ability::exert(None),
        Ability::triggered(&Trigger::exerts(Players::You)).effect(&sequence(&[
            deal_damage_to(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
