// Generated from the card store by `just card header`: notes go below the end marker.
//! Glen Elendra Guardian {2}{U}
//! Creature — Faerie Wizard, 3/4
//!
//! Flash
//! Flying
//! This creature enters with a -1/-1 counter on it.
//! {1}{U}, Remove a counter from this creature: Counter target noncreature spell. Its controller
//! draws a card.
// End of the generated card header.
// Provisional (unread 66b4ec1d6526, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlenElendraGuardian
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::remove_any()]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&sequence(&[
                counter(target()),
                draw(controller_of(target()), 1),
            ])),
    ])
    .card();
