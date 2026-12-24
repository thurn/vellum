// Generated from the card store by `just card header`: notes go below the end marker.
//! Haze of Rage {1}{R}
//! Sorcery
//!
//! Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Creatures you control get +1/+0 until end of turn.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread 91e64d1f6d6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazeOfRage
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::storm(),
    ])
    .casting(&[CastingOption::Buyback(mana("{2}"))])
    .card();
