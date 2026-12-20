// Generated from the card store by `just card header`: notes go below the end marker.
//! Argent Mutation {2}{U}
//! Instant
//!
//! Target permanent becomes an artifact in addition to its other types until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 53d573206895: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgentMutation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddTypes(Types::ARTIFACT)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
