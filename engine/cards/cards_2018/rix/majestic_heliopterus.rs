// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Heliopterus {3}{W}
//! Creature — Dinosaur, 2/2
//!
//! Flying
//! Whenever this creature attacks, another target Dinosaur you control gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread ff98cd3643d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MajesticHeliopterus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
