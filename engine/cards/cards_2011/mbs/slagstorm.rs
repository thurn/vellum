// Generated from the card store by `just card header`: notes go below the end marker.
//! Slagstorm {1}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Slagstorm deals 3 damage to each creature.
//! • Slagstorm deals 3 damage to each player.
// End of the generated card header.
// Provisional (unread e59e54cf9a64, rulings, ui): `just set debt` says what is left to settle.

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
