// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Wind {2}{U}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, each player returns a permanent they control
//! to its owner's hand instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWind
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&replace_next_draw(
            you(),
            &sequence(&[
                Effect::Choice(ChoiceEffect::EachChoosesOwn {
                    players: each_player(),
                    among: Filter::Any,
                }),
                return_to_hand(those()),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("all chosen permanents return at once")
        .interaction(&[Card::ControlMagic, Card::Divination])
        .battlefield(
            P0,
            &[
                Card::WordsOfWind,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Card::GrizzlyBears])
        .hand(P0, &[Card::ControlMagic, Card::Divination])
        .library(P0, &[Card::Island, Card::Island])
        .actions(&[
            ME.casts(Card::ControlMagic),
            Resolve,
            ME.activates(Card::WordsOfWind, 0),
            Resolve,
            ME.casts(Card::Divination),
            Resolve,
            ME.picks(Card::ControlMagic),
            ME.has(Zone::Hand, Card::ControlMagic, 1),
            ME.has(Zone::Hand, Card::Island, 1),
            THEM.has(Zone::Battlefield, Card::GrizzlyBears, 1),
            THEM.has(Zone::Hand, Card::GrizzlyBears, 0),
        ])];
}
