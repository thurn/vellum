// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogis, God of Slaughter {2}{B}{R}
//! Legendary Enchantment Creature — God, 7/5
//!
//! Indestructible
//! As long as your devotion to black and red is less than seven, Mogis isn't a creature.
//! At the beginning of each opponent's upkeep, Mogis deals 2 damage to that player unless they
//! sacrifice a creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MogisGodOfSlaughter
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        not_creature_below_devotion(Colors::BLACK.union(Colors::RED), 7),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &unless(
                &deal_damage_to(that_player(), 2),
                that_player(),
                Cost::of_parts(&[CostPart::sacrifice(creature())]),
            ),
        ),
    ])
    .card();
