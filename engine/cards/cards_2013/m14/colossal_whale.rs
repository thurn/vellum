// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Whale {5}{U}{U}
//! Creature — Whale, 5/5
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever this creature attacks, you may exile target creature defending player controls until
//! this creature leaves the battlefield. (That creature returns under its owner's control.)
// End of the generated card header.
// Provisional (unread 565acec547a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalWhale
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&may(you(), &exile_until_this_leaves(target())))])
    .card();
