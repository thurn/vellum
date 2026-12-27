// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultivator of Blades {3}{G}{G}
//! Creature — Elf Artificer, 1/1
//!
//! Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
//! Servo artifact creature tokens.)
//! Whenever this creature attacks, you may have other attacking creatures get +X/+X until end of
//! turn, where X is this creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::CultivatorOfBlades
    .abilities(&[
        fabricate(2),
        Ability::triggered(&Trigger::ATTACKS).where_x().effect(&may(
            you(),
            &modify(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                )],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SERVO]);
