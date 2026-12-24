// Generated from the card store by `just card header`: notes go below the end marker.
//! Iceman and Firestar {2}{U/R}{U/R}
//! Legendary Creature — Mutant Hero, 3/3
//!
//! Flying
//! Whenever you cast a blue spell, tap up to one target creature.
//! Whenever you cast a red spell, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread b46e16dbdc7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcemanAndFirestar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED))).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &draw(you(), 1)),
            ]),
        ),
    ])
    .card();
