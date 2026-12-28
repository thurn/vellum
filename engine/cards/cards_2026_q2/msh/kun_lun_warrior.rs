// Generated from the card store by `just card header`: notes go below the end marker.
//! K'un-Lun Warrior {1}{R}
//! Creature — Human Warrior Hero, 2/2
//!
//! When this creature enters, you may sacrifice an artifact or discard a card. If you do, draw a
//! card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KunLunWarrior
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of(
                ManaCost::NONE,
                &[CostPart::OneOf(&[
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
                    ),
                    Cost::of(ManaCost::NONE, &[CostPart::discard(Filter::Any)]),
                ])],
            ),
        ),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
