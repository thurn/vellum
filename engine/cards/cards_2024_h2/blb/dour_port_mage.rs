// Generated from the card store by `just card header`: notes go below the end marker.
//! Dour Port-Mage {1}{U}
//! Creature — Frog Wizard, 1/3
//!
//! Whenever one or more other creatures you control leave the battlefield without dying, draw a
//! card.
//! {1}{U}, {T}: Return another target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DourPortMage
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::LeavesWithoutDying,
                Subject::Another(creature()),
            )
            .whose(Players::You)
            .batched(),
        )
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
    ])
    .card();
