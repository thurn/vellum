// Generated from the card store by `just card header`: notes go below the end marker.
//! Sight of the Scalelords {4}{G}
//! Enchantment
//!
//! At the beginning of combat on your turn, creatures you control with toughness 4 or greater get
//! +2/+2 and gain vigilance until end of turn.
// End of the generated card header.
// Phase draft e41493b30a61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SightOfTheScalelords
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    toughness_at_least(4),
                ])),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
