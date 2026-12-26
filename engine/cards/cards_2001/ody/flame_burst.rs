// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Burst {1}{R}
//! Instant
//!
//! Flame Burst deals X damage to any target, where X is 2 plus the number of cards named Flame
//! Burst in all graveyards.
// End of the generated card header.
// Provisional (unread 86b91687dab1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FlameBurst
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Plus(
                2,
                &Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Named("Flame Burst"),
                }),
            ),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
