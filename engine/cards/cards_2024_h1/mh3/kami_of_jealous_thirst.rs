// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Jealous Thirst {2}{B}
//! Creature — Spirit, 1/3
//!
//! Deathtouch
//! {4}{B}: Each opponent loses 2 life and you gain 2 life. This ability costs {4}{B} less to
//! activate if you've drawn three or more cards this turn. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've drawn three or more cards this turn".
const DREW_THREE: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::KamiOfJealousThirst
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .effect(&sequence(&[
            Effect::LoseLife {
                player: Players::EachOpponent,
                amount: Amount::Fixed(2),
            },
            gain_life(you(), 2),
        ]))
        .costs_less_mana_if(&ActivationReduction {
            mana: mana("{4}{B}"),
            condition: DREW_THREE,
        })
        .once_each_turn()])
    .card();
