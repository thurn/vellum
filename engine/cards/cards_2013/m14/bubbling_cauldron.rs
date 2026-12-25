// Generated from the card store by `just card header`: notes go below the end marker.
//! Bubbling Cauldron {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice a creature: You gain 4 life.
//! {1}, {T}, Sacrifice a creature named Festering Newt: Each opponent loses 4 life. You gain life
//! equal to the life lost this way.
// End of the generated card header.
// Provisional (unread 4befd71351d9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BubblingCauldron
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&gain_life(you(), 4)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Named("Festering Newt"),
                ])),
            ],
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 4),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
