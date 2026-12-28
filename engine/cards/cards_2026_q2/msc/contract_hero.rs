// Generated from the card store by `just card header`: notes go below the end marker.
//! Contract Hero {2}{R}
//! Creature — Human Mercenary Hero, 2/3
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, this
//! creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ContractHero
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        whenever_attacks(&sequence(&[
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
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
