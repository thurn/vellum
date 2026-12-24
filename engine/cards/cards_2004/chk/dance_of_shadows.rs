// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of Shadows {3}{B}{B}
//! Sorcery — Arcane
//!
//! Creatures you control get +1/+0 and gain fear until end of turn. (They can't be blocked except
//! by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 80898fcae3c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanceOfShadows
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FEAR),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
