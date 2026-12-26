// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Chupacabra {3}{B}
//! Creature — Beast Horror, 2/3
//!
//! Whenever a creature you control explores, target creature an opponent controls gets -2/-2 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingChupacabra
    .abilities(&[
        Ability::triggered(&Trigger::explores(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
