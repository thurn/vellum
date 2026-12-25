// Generated from the card store by `just card header`: notes go below the end marker.
//! Scouring Sands {1}{R}
//! Sorcery
//!
//! Scouring Sands deals 1 damage to each creature your opponents control. Scry 1. (Look at the top
//! card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread cd99cec26178, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScouringSands
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(1),
            },
            scry(you(), 1),
        ]))])
    .card();
