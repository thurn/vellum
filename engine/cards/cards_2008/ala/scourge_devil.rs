// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge Devil {4}{R}
//! Creature — Devil, 3/3
//!
//! When this creature enters, creatures you control get +1/+0 until end of turn.
//! Unearth {2}{R} ({2}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 0e9375e94971, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeDevil
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::unearth(mana("{2}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
