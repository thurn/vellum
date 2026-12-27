// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Revelation {5}{G}{G}
//! Sorcery
//!
//! Scry 5, then reveal the top card of your library. If it's a creature card, you draw cards equal
//! to its power and you gain life equal to its toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissasRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 5),
        reveal(top_of_library(&you(), 1)),
        if_then(
            Condition::Is(those(), Filter::Types(Types::CREATURE)),
            &sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Power(those()),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(those()),
                },
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[2])
        .joined(&[Join::Then, Join::Stop, Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
