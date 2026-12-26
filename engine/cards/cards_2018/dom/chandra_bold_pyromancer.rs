// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Bold Pyromancer {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +1: Add {R}{R}. Chandra deals 2 damage to target player.
//! −3: Chandra deals 3 damage to target creature or planeswalker.
//! −7: Chandra deals 10 damage to target player and each creature and planeswalker they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraBoldPyromancer
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::Fixed(2),
                },
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    target_player(),
                    permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    ),
                ),
                amount: Amount::Fixed(10),
            }),
    ])
    .card();
