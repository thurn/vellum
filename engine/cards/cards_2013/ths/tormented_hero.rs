// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormented Hero {B}
//! Creature — Human Warrior, 2/1
//!
//! This creature enters tapped.
//! Heroic — Whenever you cast a spell that targets this creature, each opponent loses 1 life. You
//! gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (unread 2a0bdcc4e661, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentedHero
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
