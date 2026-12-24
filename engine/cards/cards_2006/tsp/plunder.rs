// Generated from the card store by `just card header`: notes go below the end marker.
//! Plunder {4}{R}
//! Sorcery
//!
//! Destroy target artifact or land.
//! Suspend 4—{1}{R} (Rather than cast this card from your hand, you may pay {1}{R} and exile it
//! with four time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 4b621aeb335c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plunder
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
            ))
            .effect(&destroy(target())),
        Ability::suspend(4, mana("{1}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
