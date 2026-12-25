// Generated from the card store by `just card header`: notes go below the end marker.
//! Hopeful Initiate {W}
//! Creature — Human Warlock, 1/2
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! {2}{W}, Remove two +1/+1 counters from among creatures you control: Destroy target artifact or
//! enchantment.
// End of the generated card header.
// Provisional (unread 1693069d8f7d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopefulInitiate
    .abilities(&[
        Ability::TRAINING,
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[CostPart::remove_counters_among(
                CounterKind::PlusOne,
                2,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .card();
