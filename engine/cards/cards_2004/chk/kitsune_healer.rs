// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Healer {3}{W}
//! Creature — Fox Cleric, 2/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {T}: Prevent all damage that would be dealt to target legendary creature this turn.
// End of the generated card header.
// Provisional (unread 8afd9e7458cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KitsuneHealer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            )),
    ])
    .card();
