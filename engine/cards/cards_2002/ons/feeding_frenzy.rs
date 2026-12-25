// Generated from the card store by `just card header`: notes go below the end marker.
//! Feeding Frenzy {2}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn, where X is the number of Zombies on the
//! battlefield.
// End of the generated card header.
// Provisional (unread 1764b71364ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedingFrenzy
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
