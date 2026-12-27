// Generated from the card store by `just card header`: notes go below the end marker.
//! Formless Nurturing {3}{G}
//! Sorcery
//!
//! Manifest the top card of your library, then put a +1/+1 counter on it. (To manifest a card, put
//! it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost
//! if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FormlessNurturing
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::manifest_top(&Players::You, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Fixed(1),
        },
    ]))])
    .card();
