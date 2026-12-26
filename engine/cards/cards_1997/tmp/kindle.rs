// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindle {1}{R}
//! Instant
//!
//! Kindle deals X damage to any target, where X is 2 plus the number of cards named Kindle in all
//! graveyards.
// End of the generated card header.
// Provisional (unread a2b82fe9f79c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Kindle
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Plus(
                2,
                &Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Named("Kindle"),
                }),
            ),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
