// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Reality {5}{B}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker
//! of their choice. If the player can't, they lose 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::CruelReality
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(&sequence(
            &[
                sacrifice_chosen(
                    that_player(),
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    1,
                ),
                lose_life(Players::Unable, 5),
            ],
        )),
    ])
    .card();
