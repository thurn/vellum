// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecration Elemental {3}{B}
//! Creature — Elemental, 8/8
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever a player casts a spell, sacrifice a creature.
// End of the generated card header.
// Provisional (unread 604100b0c5d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DesecrationElemental
        .keywords(Keywords::FEAR)
        .abilities(&[
            Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
                .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        ])
        .card();
