// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowd-Control Warden {3}{G}{W}
//! Creature — Centaur Soldier, 4/4
//!
//! As this creature enters or is turned face up, put X +1/+1 counters on it, where X is the number
//! of other creatures you control.
//! Disguise {3}{G/W}{G/W} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of other creatures you control."
const OTHER_CREATURES: &Amount =
    &Amount::Count(&Objects::Other(&permanents(creature_you_control())));

pub static CARD: CardDef = Printed::CrowdControlWarden
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            OTHER_CREATURES,
        ))
        .where_x(),
        Ability::replacing(&Replacement::turned_face_up_with_counters(
            CounterKind::PlusOne,
            OTHER_CREATURES,
        ))
        .where_x()
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{3}{G/W}{G/W}")))])
    .card();
