// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Outburst {1}{R}{G}
//! Instant
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 84bfb64ce8f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViolentOutburst
    .abilities(&[
        Ability::cascade(),
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
