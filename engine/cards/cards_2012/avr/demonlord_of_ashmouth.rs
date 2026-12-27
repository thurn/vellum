// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonlord of Ashmouth {2}{B}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! When this creature enters, exile it unless you sacrifice another creature.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonlordOfAshmouth
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))]),
            ),
            if_then(Condition::Not(&Condition::Did), &exile(this())),
        ])),
        Ability::undying(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
