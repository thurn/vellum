// Generated from the card store by `just card header`: notes go below the end marker.
//! The Gold Saucer
//! Land — Town
//!
//! {T}: Add {C}.
//! {2}, {T}: Flip a coin. If you win the flip, create a Treasure token.
//! {3}, {T}, Sacrifice two artifacts: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TheGoldSaucer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_win_the_flip(), &create_tokens(you(), &TREASURE, 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
