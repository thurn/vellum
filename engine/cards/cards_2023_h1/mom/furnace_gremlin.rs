// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Gremlin {1}{R}
//! Creature — Phyrexian Gremlin, 1/2
//!
//! {1}{R}: This creature gets +1/+0 until end of turn.
//! When this creature dies, incubate X, where X is its power. (Create an Incubator token with X
//! +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
// End of the generated card header.
// Provisional (unread 734b00620d38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceGremlin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Power(
                Objects::This,
            )))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
