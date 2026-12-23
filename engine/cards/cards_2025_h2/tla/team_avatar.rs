// Generated from the card store by `just card header`: notes go below the end marker.
//! Team Avatar {2}{W}
//! Enchantment
//!
//! Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the
//! number of creatures you control.
//! {2}{W}, Discard this card: It deals damage equal to the number of creatures you control to
//! target creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::TeamAvatar
    .abilities(&[
        Ability::triggered(
            &const { Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You) },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::plus_pt_by(&CREATURES, &CREATURES)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: CREATURES,
            }),
    ])
    .card();
