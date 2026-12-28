// Generated from the card store by `just card header`: notes go below the end marker.
//! Trophy Hunter {2}{G}
//! Creature — Human Archer, 2/3
//!
//! {1}{G}: This creature deals 1 damage to target creature with flying.
//! Whenever a creature with flying dealt damage by this creature this turn dies, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FLIER_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::TrophyHunter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::triggered(&FLIER_DIES).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
