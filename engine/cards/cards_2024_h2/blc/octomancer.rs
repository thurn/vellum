// Generated from the card store by `just card header`: notes go below the end marker.
//! Octomancer {3}{G}{U}
//! Creature — Frog Druid, 3/3
//!
//! Gift an Octopus (You may promise an opponent a gift as you cast this spell. If you do, when it
//! enters, they create an 8/8 blue Octopus creature token.)
//! At the beginning of each end step, create a token that's a copy of target creature token that
//! entered the battlefield this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{GIFT_AN_OCTOPUS, OCTOPUS};

pub static CARD: CardDef = Printed::Octomancer
    .abilities(&[
        Ability::gift_enters(&GIFT_AN_OCTOPUS),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Token,
                    Filter::EnteredThisTurn,
                ]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&OCTOPUS]);
