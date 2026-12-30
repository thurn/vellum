// Generated from the card store by `just card header`: notes go below the end marker.
//! Megaton's Fate {5}{R}
//! Sorcery
//!
//! Choose one —
//! • Disarm — Destroy target artifact. Create four Treasure tokens.
//! • Detonate — Megaton's Fate deals 8 damage to each creature. Each player gets four rad counters.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MegatonsFate
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[destroy(target()), create_tokens(you(), &TREASURE, 4)]),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(8),
                },
                add_player_counters(each_player(), CounterKind::Rad, 4),
            ]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&TREASURE]);
