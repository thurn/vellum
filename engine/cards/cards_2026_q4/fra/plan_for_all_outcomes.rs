// Generated from the card store by `just card header`: notes go below the end marker.
//! Plan for All Outcomes {3}{U}
//! Enchantment
//!
//! When this enchantment enters, the owner of up to one other target nonland permanent puts it on
//! their choice of the top or bottom of their library.
//! Whenever you cast your first noncreature spell each turn, empower Jace 1. (Put a loyalty counter
//! on a Jace token you control. If you don't control one, first create a blue Jace planeswalker
//! token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanForAllOutcomes
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
        Ability::triggered(
            &Trigger::casts(Players::You, noncreature()).numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&empower_jace(Amount::Fixed(1))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&JACE_TOKEN]);
