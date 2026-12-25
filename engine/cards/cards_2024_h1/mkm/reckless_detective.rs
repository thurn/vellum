// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Detective {1}{R}
//! Creature — Devil Detective, 0/3
//!
//! Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, draw
//! a card and this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessDetective
    .abilities(&[whenever_attacks(&sequence(&[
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
        if_then(
            Condition::Did,
            &sequence(&[
                draw(you(), 1),
                modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ]),
        ),
    ]))])
    .card();
