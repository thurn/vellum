// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Out the Trash {1}{R}
//! Instant
//!
//! Take Out the Trash deals 3 damage to target creature or planeswalker. If you control a Raccoon,
//! you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeOutTheTrash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            if_then(
                exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Raccoon),
                    yours(),
                ]))),
                &sequence(&[
                    may(you(), &discard(you(), 1)),
                    if_then(if_you_do(), &draw(you(), 1)),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
