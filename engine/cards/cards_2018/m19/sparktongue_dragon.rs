// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparktongue Dragon {3}{R}{R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! When this creature enters, you may pay {2}{R}. When you do, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 92a07dbc3a01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparktongueDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}{R}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
