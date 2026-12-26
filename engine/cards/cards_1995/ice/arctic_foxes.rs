// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Foxes {1}{W}
//! Creature — Fox, 1/1
//!
//! This creature can't be blocked by creatures with power 2 or greater as long as defending player
//! controls a snow land.
// End of the generated card header.
// Provisional (unread df739f6ffa1c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticFoxes
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(2)),
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
