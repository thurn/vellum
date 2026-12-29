// Generated from the card store by `just card header`: notes go below the end marker.
//! Pox {B}{B}{B}
//! Sorcery
//!
//! Each player loses a third of their life, then discards a third of the cards in their hand, then
//! sacrifices a third of the creatures they control of their choice, then sacrifices a third of the
//! lands they control of their choice. Round up each time.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn third(of: &'static Amount) -> Amount {
    Amount::Fraction {
        of,
        divisor: 3,
        round_up: true,
    }
}

const fn sacrifice_third(filter: Filter, theirs: &'static Amount) -> Effect {
    Effect::SacrificeChosen {
        player: each_player(),
        filter,
        count: third(theirs),
        distinct_types: Types::NONE,
        other: false,
    }
}

pub static CARD: CardDef = Printed::Pox
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: third(&Amount::Life(Players::ThatPlayer)),
            },
        ),
        Effect::Discard {
            player: each_player(),
            count: third(&Amount::Count(&hand_of(&Players::ThatPlayer))),
        },
        sacrifice_third(
            Filter::Types(Types::CREATURE),
            &Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::CREATURE),
            )),
        ),
        sacrifice_third(
            Filter::Types(Types::LAND),
            &Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::LAND),
            )),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
