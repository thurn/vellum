// Generated from the card store by `just card header`: notes go below the end marker.
//! Fulminous Forte {2}{R}
//! Instant
//!
//! Choose one —
//! • Fulminous Forte deals 1 damage to each creature and planeswalker your opponents control.
//! • Fulminous Forte deals 5 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

pub static CARD: CardDef = Printed::FulminousForte
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(CREATURE_OR_PLANESWALKER),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &[TargetSpec::permanent(Filter::Types(
                CREATURE_OR_PLANESWALKER,
            ))],
        ),
    ]))])
    .card();
