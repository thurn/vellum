// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnetic Flux {2}{U}
//! Instant
//!
//! Artifact creatures you control gain flying until end of turn.
// End of the generated card header.
// Provisional (unread b38f731c467a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagneticFlux
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
