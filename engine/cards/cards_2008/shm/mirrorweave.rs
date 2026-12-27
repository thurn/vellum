// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorweave {2}{W/U}{W/U}
//! Instant
//!
//! Each other creature becomes a copy of target nonlegendary creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHERS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::Mirrorweave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            creature(),
        ])))
        .effect(&become_copy(OTHERS, target(), Duration::EndOfTurn))])
    .card();
