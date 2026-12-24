// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarecrone {3}
//! Artifact Creature — Scarecrow, 1/2
//!
//! {1}, Sacrifice a Scarecrow: Draw a card.
//! {4}, {T}: Return target artifact creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread ab81c6d1bcb6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scarecrone
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Scarecrow))],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
