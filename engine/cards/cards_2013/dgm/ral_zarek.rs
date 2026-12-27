// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral Zarek {2}{U}{R}
//! Legendary Planeswalker — Ral, loyalty 4
//!
//! +1: Tap target permanent, then untap another target permanent.
//! −2: Ral Zarek deals 3 damage to any target.
//! −7: Flip five coins. Take an extra turn after this one for each coin that comes up heads.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalZarek
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .targeting(&[
                TargetSpec::permanent(Filter::Any),
                TargetSpec::permanent(Filter::Any).distinct(),
            ])
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Untap(nth_target(1)),
            ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::loyalty(-7)).effect(&Effect::flip_coins(&CoinFlips::count_heads(
            5,
            &do_times(&Amount::ThatMany, &extra_turn(you())),
        ))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
