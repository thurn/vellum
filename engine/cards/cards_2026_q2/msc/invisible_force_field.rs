// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisible Force Field {1}{W}
//! Instant
//!
//! Up to four target permanents you control gain indestructible until end of turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 2d9bb207cf55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvisibleForceField
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                4,
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::rebound(),
    ])
    .card();
