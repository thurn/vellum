// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana of the Veil {1}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 3
//!
//! +1: Each player discards a card.
//! −2: Target player sacrifices a creature.
//! −6: Separate all permanents target player controls into two piles. That player sacrifices all
//! permanents in the pile of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaOfTheVeil
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&discard(each_player(), 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(target_player(), creature(), 1)),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                separate_permanents(target_player(), Filter::Any),
                sacrifice(those()),
            ])),
    ])
    .card();
