// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Spite {1}{R}
//! Instant
//!
//! Volcanic Spite deals 3 damage to target creature, planeswalker, or battle. You may put a card
//! from your hand on the bottom of your library. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicSpite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        )))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, Filter::Any),
                Prompt::new(Purpose::PutOnBottom).most(1),
            ),
            put_into_library(those(), LibraryPosition::Bottom),
            if_then(Condition::Did, &draw(you(), 1)),
        ]))])
    .card();
