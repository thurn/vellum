// Generated from the card store by `just card header`: notes go below the end marker.
//! Coveted Peacock {3}{U}{U}
//! Creature — Bird, 3/4
//!
//! Flying
//! Whenever this creature attacks, you may goad target creature defending player controls. (Until
//! your next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovetedPeacock
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&may(you(), &goad(target())))])
    .card();
