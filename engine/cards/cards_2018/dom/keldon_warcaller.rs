// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Warcaller {1}{R}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, put a lore counter on target Saga you control.
// End of the generated card header.
// Provisional (unread 8026179beeb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonWarcaller
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::Lore, 1))])
    .card();
