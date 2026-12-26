// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweet-Gum Recluse {4}{G}{G}
//! Creature — Spider, 0/3
//!
//! Flash
//! Cascade
//! Reach
//! When this creature enters, put three +1/+1 counters on each of any number of target creatures
//! that entered this turn.
// End of the generated card header.
// Provisional (unread 8bb8aa90cc3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SweetGumRecluse
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[
        Ability::cascade(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
    ])
    .card();
