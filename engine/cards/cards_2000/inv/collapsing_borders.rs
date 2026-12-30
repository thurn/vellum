// Generated from the card store by `just card header`: notes go below the end marker.
//! Collapsing Borders {3}{R}
//! Enchantment
//!
//! Domain — At the beginning of each player's upkeep, that player gains 1 life for each basic land
//! type among lands they control. Then this enchantment deals 3 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollapsingBorders
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&sequence(&[
                Effect::GainLife {
                    player: that_player(),
                    amount: Amount::Distinct(
                        Quality::BasicLandType,
                        &permanents_controlled_by(&that_player(), Filter::Types(Types::LAND)),
                    ),
                },
                deal_damage_to(that_player(), 3),
            ]))
            .domain(),
    ])
    .card();
