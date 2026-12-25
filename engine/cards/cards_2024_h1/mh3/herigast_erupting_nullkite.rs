// Generated from the card store by `just card header`: notes go below the end marker.
//! Herigast, Erupting Nullkite {9}
//! Legendary Creature — Eldrazi Dragon, 6/6
//!
//! Emerge {6}{R}{R} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, you may exile your hand. If you do, draw three cards.
//! Flying
//! Each creature spell you cast has emerge. The emerge cost is equal to its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerigastEruptingNullkite
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::emerge(
        mana("{6}{R}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    )])
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&sequence(&[
                may(you(), &exile(hand_of(&Players::You))),
                if_then(if_you_do(), &draw(you(), 3)),
            ])),
        Ability::rule_change(&RuleChange::spells_have_emerge(
            Players::You,
            Filter::Types(Types::CREATURE),
        )),
    ])
    .card();
