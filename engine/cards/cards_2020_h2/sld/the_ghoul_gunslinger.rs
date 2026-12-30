// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ghoul, Gunslinger {1}{B}{B}
//! Legendary Creature — Zombie Mutant Rogue, 2/3
//!
//! First strike
//! Whenever The Ghoul or another nontoken Zombie or Mutant you control dies, target player gets two
//! rad counters. If that player is you, create a Treasure token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ANOTHER_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Zombie),
            Filter::Subtype(Subtype::Mutant),
        ]),
        nontoken(),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::TheGhoulGunslinger
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&ANOTHER_DIES)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            add_player_counters(target_player(), CounterKind::Rad, 2),
            if_then(
                Condition::IsPlayer(target_player(), Players::You),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);
