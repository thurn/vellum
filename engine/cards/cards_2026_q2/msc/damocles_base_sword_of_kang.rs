// Generated from the card store by `just card header`: notes go below the end marker.
//! Damocles Base, Sword of Kang {4}{B}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Flying, deathtouch
//! Whenever Damocles Base deals combat damage to a player, that player faces a villainous choice —
//! They sacrifice a nontoken creature of their choice, or they lose 2 life and you draw two cards.
//! Crew 3
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DamoclesBaseSwordOfKang
    .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&villainous_choice(
            that_player(),
            &[
                sacrifice_chosen(that_player(), Filter::All(&[creature(), nontoken()]), 1),
                sequence(&[lose_life(that_player(), 2), draw(you(), 2)]),
            ],
        )),
        Ability::crew(3),
    ])
    .card();
