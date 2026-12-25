// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of Shared Souls {2}{U}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains
//! attached to it, you may have that creature become a copy of another target creature you control.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

const THIS_EQUIPMENT: Objects = Objects::This;

pub static CARD: CardDef = Printed::BladeOfSharedSouls
    .abilities(&[
        for_mirrodin(),
        Ability::triggered(&Trigger::becomes_attached(
            vellum_card::Subject::This,
            &creature(),
        ))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other_than_that(),
        )
        .effect(&may(
            you(),
            &become_copy(
                Objects::TriggeredOn,
                target(),
                Duration::WhileAttachedToIt(&THIS_EQUIPMENT),
            ),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&REBEL]);
