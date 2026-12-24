// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Battledriver {2}{R}{R}
//! Creature — Ogre Warrior, 3/3
//!
//! Whenever another creature you control enters, that creature gets +2/+0 and gains haste until end
//! of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Phase draft 39fcfccf279f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OgreBattledriver
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
