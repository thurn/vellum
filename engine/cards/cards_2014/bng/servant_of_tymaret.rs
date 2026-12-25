// Generated from the card store by `just card header`: notes go below the end marker.
//! Servant of Tymaret {2}{B}
//! Creature — Zombie, 1/3
//!
//! Inspired — Whenever this creature becomes untapped, each opponent loses 1 life. You gain life
//! equal to the life lost this way.
//! {2}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 355550873342, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ServantOfTymaret
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_UNTAPPED)
            .inspired()
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ])),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
