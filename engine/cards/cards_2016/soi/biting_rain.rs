// Generated from the card store by `just card header`: notes go below the end marker.
//! Biting Rain {2}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 487436554461, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitingRain
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();
