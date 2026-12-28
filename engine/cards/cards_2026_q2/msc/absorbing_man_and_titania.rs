// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorbing Man and Titania {3}{R}{G}
//! Legendary Creature — Human Villain, 4/5
//!
//! Double all damage that creature sources you control would deal.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsorbingManAndTitania
    .abilities(&[Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                to: None,
                combat: None,
            }
        },
        2,
    ))])
    .wordings(&[Wording::of(0).says_double_all()])
    .card();
