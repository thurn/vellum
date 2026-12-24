// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Warmonger {1}{B}{R}
//! Creature — Orc Pirate, 3/3
//!
//! At the beginning of combat on your turn, you may sacrifice another creature. If you do, this
//! creature gets +2/+2 and gains trample until end of turn. (It can deal excess combat damage to
//! the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 1672f7cb9729, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetWarmonger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(
                    you(),
                    &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
                ),
                if_then(
                    Condition::Did,
                    &modify(
                        this(),
                        &[
                            Modification::ModifyPt(2, 2),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ]),
        ),
    ])
    .card();
