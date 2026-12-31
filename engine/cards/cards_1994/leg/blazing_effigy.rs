// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Effigy {1}{R}
//! Creature — Elemental, 0/3
//!
//! When this creature dies, it deals X damage to target creature, where X is 3 plus the amount of
//! damage dealt to this creature this turn by other sources named Blazing Effigy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingEffigy
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                3,
                &Amount::DamageTakenThisTurnFrom(
                    &Objects::This,
                    &Filter::Named(Card::BlazingEffigy),
                ),
            ),
        })
        .where_x()])
    .card();
