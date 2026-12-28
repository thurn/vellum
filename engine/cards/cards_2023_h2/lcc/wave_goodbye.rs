// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave Goodbye {2}{U}{U}
//! Sorcery
//!
//! Return each creature without a +1/+1 counter on it to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveGoodbye
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&with_counter(CounterKind::PlusOne)),
        ])))),
    ])
    .wordings(&[Wording::of(0).says_each().refers(&[(0, Reference::It)])])
    .card();
