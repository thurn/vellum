// Generated from the card store by `just card header`: notes go below the end marker.
//! Tal Shiar Operative {1}{B}
//! Creature — Romulan Officer Spy, 2/2
//!
//! Whenever this creature attacks, choose one —
//! • Target creature you control gains deathtouch until end of turn.
//! • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 036fe4153090, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalShiarOperative
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
    ])
    .card();
