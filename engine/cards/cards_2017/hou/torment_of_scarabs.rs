// Generated from the card store by `just card header`: notes go below the end marker.
//! Torment of Scarabs {3}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player loses 3 life unless they sacrifice a
//! nonland permanent of their choice or discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(that_player(), 3);

pub static CARD: CardDef = Printed::TormentOfScarabs
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
            &Effect::Unless {
                effect: &LOSE,
                player: that_player(),
                cost: Cost::of_parts(&EITHER_PART),
            },
        ),
    ])
    .card();
