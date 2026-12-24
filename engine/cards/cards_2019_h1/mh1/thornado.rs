// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornado {2}{G}
//! Instant
//!
//! Destroy target creature with flying.
//! Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 399ea853ed2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thornado
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{1}{G}")),
    ])
    .card();
