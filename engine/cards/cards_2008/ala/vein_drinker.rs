// Generated from the card store by `just card header`: notes go below the end marker.
//! Vein Drinker {4}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! {R}, {T}: This creature deals damage equal to its power to target creature. That creature deals
//! damage equal to its power to this creature.
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 770e997f1577, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::VeinDrinker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(Objects::This),
                },
                damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::Power(target()),
                ),
            ])),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
