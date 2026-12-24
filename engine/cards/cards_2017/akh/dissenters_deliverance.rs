// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissenter's Deliverance {1}{G}
//! Instant
//!
//! Destroy target artifact.
//! Cycling {G} ({G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c4d4ac85fa36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissentersDeliverance
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{G}")),
    ])
    .card();
