// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Fire {2}{R}
//! Sorcery
//!
//! Choose one —
//! • Into the Fire deals 2 damage to each creature, planeswalker, and battle.
//! • Put any number of cards from your hand on the bottom of your library, then draw that many
//! cards plus one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheFire
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(
                    Types::CREATURE
                        .union(Types::PLANESWALKER)
                        .union(Types::BATTLE),
                ))),
                amount: Amount::Fixed(2),
            },
            &[],
        ),
        Mode::new(
            &sequence(&[
                put_any_on_bottom(you()),
                Effect::Draw {
                    player: you(),
                    count: Amount::Plus(1, &Amount::ThatMany),
                },
            ]),
            &[],
        ),
    ]))])
    .card();
