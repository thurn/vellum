// Generated from the card store by `just card header`: notes go below the end marker.
//! Keys to the House {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {3}, {T}, Sacrifice this artifact: Lock or unlock a door of target Room you control. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeysToTheHouse
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&lock_or_unlock_a_door(target()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Room), yours()]),
            ))
            .as_a_sorcery(),
    ])
    .card();
