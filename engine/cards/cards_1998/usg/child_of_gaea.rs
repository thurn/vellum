// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of Gaea {3}{G}{G}{G}
//! Creature — Elemental, 7/7
//!
//! Trample
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread b4259754b6ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ChildOfGaea
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
            Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
        ])
        .card();
