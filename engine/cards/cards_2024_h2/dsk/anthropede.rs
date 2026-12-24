// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthropede {3}{G}
//! Creature — Insect, 3/4
//!
//! Reach
//! When this creature enters, you may discard a card or pay {2}. When you do, destroy target Room.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anthropede
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::OneOf(&[
                    Cost::of_parts(&[CostPart::discard(Filter::Any)]),
                    Cost::mana(mana("{2}")),
                ])]),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Room),
            ))
            .effect(&destroy(target())),
    ])
    .card();
