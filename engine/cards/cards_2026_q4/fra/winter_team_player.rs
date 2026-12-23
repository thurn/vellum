// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter, Team Player {4}{R}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Whenever you cast a noncreature spell, creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft e2cf6207598f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterTeamPlayer
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
