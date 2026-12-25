// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoshi Warrior Exemplars {3}{G}
//! Creature — Human Warrior Ally, 4/3
//!
//! Whenever this creature attacks, if you control eight or more lands, creatures you control get
//! +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 91897f6d8eb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyoshiWarriorExemplars
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
