// Generated from the card store by `just card header`: notes go below the end marker.
//! Slagstorm {1}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Slagstorm deals 3 damage to each creature.
//! • Slagstorm deals 3 damage to each player.
// End of the generated card header.
// Phase draft e59e54cf9a64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Slagstorm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(3),
            },
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Players(each_player()),
                amount: Amount::Fixed(3),
            },
            &[],
        ),
    ]))])
    .card();
