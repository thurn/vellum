// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Replication {2}{U}{U}
//! Sorcery
//!
//! Kicker {5} (You may pay an additional {5} as you cast this spell.)
//! Create a token that's a copy of target creature. If this spell was kicked, create five of those
//! tokens instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfReplication
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &create_copies_arriving(you(), target(), Amount::Fixed(5), None, &Arrival::NONE),
            &create_copy(you(), target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
