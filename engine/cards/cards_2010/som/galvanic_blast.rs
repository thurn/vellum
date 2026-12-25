// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Blast {R}
//! Instant
//!
//! Galvanic Blast deals 2 damage to any target.
//! Metalcraft — Galvanic Blast deals 4 damage instead if you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 51aa67e25fcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &deal_damage_to_any_target(4),
            &deal_damage_to_any_target(2),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Metalcraft")])
    .card();
