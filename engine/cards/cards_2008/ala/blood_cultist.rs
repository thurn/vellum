// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Cultist {1}{B}{R}
//! Creature — Human Wizard, 1/1
//!
//! {T}: This creature deals 1 damage to target creature.
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 134f666cdffe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::BloodCultist
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
