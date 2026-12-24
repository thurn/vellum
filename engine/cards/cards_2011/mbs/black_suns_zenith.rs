// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Sun's Zenith {X}{B}{B}
//! Sorcery
//!
//! Put X -1/-1 counters on each creature. Shuffle Black Sun's Zenith into its owner's library.
// End of the generated card header.
// Provisional (unread 09afb8a5f420, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackSunsZenith
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::AddCounters {
            objects: permanents(Filter::Types(Types::CREATURE)),
            kind: CounterKind::MinusOne,
            count: Amount::X,
        },
        shuffle_into(Players::OwnerOf(this()), this()),
    ]))])
    .card();
