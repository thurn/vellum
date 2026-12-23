// Generated from the card store by `just card header`: notes go below the end marker.
//! The Howling Commandos {1}{W}
//! Legendary Creature — Human Soldier Hero, 3/1
//!
//! {5}: Creatures you control get +1/+1 until end of turn. Soldiers you control gain vigilance
//! until end of turn.
// End of the generated card header.
// Phase draft 5bcf266dc704: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheHowlingCommandos
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}"))).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Soldier),
                ])),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
