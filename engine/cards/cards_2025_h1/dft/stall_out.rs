// Generated from the card store by `just card header`: notes go below the end marker.
//! Stall Out {1}{U}
//! Sorcery
//!
//! Tap target creature or Vehicle, then put three stun counters on it. (If a permanent with a stun
//! counter would become untapped, remove one from it instead.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StallOut
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 3),
            ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();
