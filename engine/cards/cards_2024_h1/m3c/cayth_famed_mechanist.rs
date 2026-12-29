// Generated from the card store by `just card header`: notes go below the end marker.
//! Cayth, Famed Mechanist {1}{U}{R}{W}
//! Legendary Creature — Dwarf Artificer, 3/3
//!
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
//! Other nontoken creatures you control have fabricate 1.
//! {2}, {T}: Choose one —
//! • Populate.
//! • Proliferate.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::CaythFamedMechanist
    .abilities(&[
        fabricate(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[creature(), yours(), nontoken()]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated_modal(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &Modal::choose_one(&[
                Mode::new(&populate(), &[]),
                Mode::new(&Effect::Proliferate, &[]),
            ]),
        ),
    ])
    .grants(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
