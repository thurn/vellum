// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Exterminator {1}{R}
//! Creature — Vampire Archer, 1/1
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! {2}{R}: This creature deals damage to target creature equal to the number of +1/+1 counters on
//! this creature.
// End of the generated card header.
// Provisional (unread bc3d30f66d0e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathExterminator
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();
