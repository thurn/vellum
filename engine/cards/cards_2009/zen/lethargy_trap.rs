// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethargy Trap {3}{U}
//! Instant — Trap
//!
//! If three or more creatures are attacking, you may pay {U} rather than pay this spell's mana
//! cost.
//! Attacking creatures get -3/-0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LethargyTrap
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(-3, 0)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        mana("{U}"),
        &[],
    )])
    .card();
