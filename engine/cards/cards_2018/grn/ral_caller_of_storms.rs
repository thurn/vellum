// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral, Caller of Storms {4}{U}{R}
//! Legendary Planeswalker — Ral, loyalty 4
//!
//! +1: Draw a card.
//! −2: Ral deals 3 damage divided as you choose among one, two, or three targets.
//! −7: Draw seven cards. Ral deals 7 damage to each creature your opponents control.
// End of the generated card header.
// Provisional (unread 85b5b58e0871, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalCallerOfStorms
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target().range(1, 3))
            .effect(&deal_divided(3)),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            draw(you(), 7),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(7),
            },
        ])),
    ])
    .card();
