// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainsaw {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, it deals 3 damage to up to one target creature.
//! Whenever one or more creatures die, put a rev counter on this Equipment.
//! Equipped creature gets +X/+0, where X is the number of rev counters on this Equipment.
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chainsaw
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .batched()
            },
        )
        .effect(&add_counters(this(), CounterKind::Rev, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Rev),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::equip(mana("{3}")),
    ])
    .card();
