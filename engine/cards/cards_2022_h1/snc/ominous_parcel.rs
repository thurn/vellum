// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Parcel {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {5}, {T}, Sacrifice this artifact: It deals 4 damage to target creature.
// End of the generated card header.
// Phase draft b50a936b0f9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OminousParcel
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
