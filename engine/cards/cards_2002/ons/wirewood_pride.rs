// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Pride {G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield.
// End of the generated card header.
// Provisional (unread 425c5fa73a7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodPride
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
