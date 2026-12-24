// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of the Pride {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end
//! of turn.
// End of the generated card header.
// Provisional (unread e87f1c667050, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroOfThePride
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
