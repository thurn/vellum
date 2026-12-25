// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Vapors {3}{B}
//! Sorcery
//!
//! Target player sacrifices a creature of their choice. You gain life equal to that creature's
//! toughness.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 4d3dea972225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumingVapors
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(Objects::Sacrificed),
                },
            ])),
        Ability::rebound(),
    ])
    .card();
