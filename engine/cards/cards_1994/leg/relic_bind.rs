// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Bind {2}{U}
//! Enchantment — Aura
//!
//! Enchant artifact an opponent controls
//! Whenever enchanted artifact becomes tapped, choose one —
//! • This Aura deals 1 damage to target player or planeswalker.
//! • Target player gains 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicBind
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .choosing(&Modal::choose_one(&[
                Mode::new(
                    &deal_damage_to_any_target(1),
                    &[TargetSpec::one(
                        TargetKind::PermanentOrPlayer,
                        Filter::Types(Types::PLANESWALKER),
                    )],
                ),
                Mode::new(&gain_life(target_player(), 1), &[TargetSpec::player()]),
            ])),
    ])
    .card();
