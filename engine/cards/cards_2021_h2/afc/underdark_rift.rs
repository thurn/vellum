// Generated from the card store by `just card header`: notes go below the end marker.
//! Underdark Rift
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}, Exile this land: Roll a d10. Put target artifact, creature, or planeswalker into its
//! owner's library just beneath the top X cards of that library, where X is the result. Activate
//! only as a sorcery.
// End of the generated card header.

use crate::prelude::*;

static SWALLOW: Effect = sequence(&[
    Effect::roll_d(10, &[]),
    put_into_library(target(), LibraryPosition::Below(&Amount::ThatMany)),
]);

pub static CARD: CardDef = Printed::UnderdarkRift
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::EXILE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::PLANESWALKER),
                ),
            ))
            .as_a_sorcery()
            .effect(&SWALLOW),
    ])
    .card();
