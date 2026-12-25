// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Bat {2}{B}
//! Creature — Bat, 2/2
//!
//! Flying
//! At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.
//!
//! Stalking Vampire
//! Creature — Vampire, 5/5
//!
//! At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.
// End of the generated card header.
// Provisional (unread 4b212c620b0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ScreechingBat,
    PrintedShape::ScreechingBat,
    &[
        Printed::ScreechingBat
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        may_pay(you(), mana("{2}{B}{B}")),
                        if_then(if_you_do(), &transform(this())),
                    ]),
                ),
            ]),
        Printed::StalkingVampire.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{B}{B}")),
            if_then(if_you_do(), &transform(this())),
        ]))]),
    ],
);
