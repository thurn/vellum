// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Brass Dragon {5}{B}{B}
//! Creature — Elder Dragon, 7/6
//!
//! Flying
//! Whenever this creature deals combat damage to a player, roll a d20. When you do, put any number
//! of target creature cards with total mana value X or less from graveyards onto the battlefield
//! under your control, where X is the result.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientBrassDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::roll_d(20, &[]),
            reflexive_always_carrying(1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::up_to(u8::MAX, TargetKind::GraveyardCard, creature())
                    .total_at_most(Stat::ManaValue, &Amount::Carried),
            )
            .effect(&put_onto_battlefield(&onto_battlefield_under(
                target(),
                you(),
            ))),
    ])
    .card();
