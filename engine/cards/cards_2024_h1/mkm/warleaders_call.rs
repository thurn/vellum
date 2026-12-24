// Generated from the card store by `just card header`: notes go below the end marker.
//! Warleader's Call {1}{R}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
//! Whenever a creature you control enters, this enchantment deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 1c55f2616b7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WarleadersCall
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
