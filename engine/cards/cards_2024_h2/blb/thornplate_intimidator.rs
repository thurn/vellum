// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornplate Intimidator {3}{B}
//! Creature — Rat Rogue, 4/3
//!
//! Offspring {3} (You may pay an additional {3} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature enters, target opponent loses 3 life unless they sacrifice a nonland
//! permanent of their choice or discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(target_player(), 3);

pub static CARD: CardDef = Printed::ThornplateIntimidator
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Unless {
                effect: &LOSE,
                player: target_player(),
                cost: Cost::of_parts(&EITHER_PART),
            }),
    ])
    .casting(&[CastingOption::Offspring(mana("{3}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
