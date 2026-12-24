// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Spider, Maybelle Reilly {1}{R}
//! Legendary Creature — Spider Human Hero, 1/3
//!
//! Reach
//! Whenever you discard a card, put a +1/+1 counter on target Spider you control.
// End of the generated card header.
// Provisional (unread 5e6a9b290276, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LadySpiderMaybelleReilly
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Spider),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
