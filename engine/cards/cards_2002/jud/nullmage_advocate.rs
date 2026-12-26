// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullmage Advocate {2}{G}
//! Creature — Insect Druid, 2/3
//!
//! {T}: Return two target cards from an opponent's graveyard to their hand. Destroy target artifact
//! or enchantment.
// End of the generated card header.
// Provisional (unread b272ab4d2579, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullmageAdvocate
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::exactly(
                2,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            destroy(nth_target(1)),
        ]))])
    .card();
