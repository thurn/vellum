// Generated from the card store by `just card header`: notes go below the end marker.
//! Sardian Avenger {1}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! First strike, trample
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! artifacts your opponents control.
//! Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this
//! creature deals 1 damage to that player.
// End of the generated card header.
// Phase draft 1a0971f20205: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SardianAvenger
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&TRIGGER_0)
            .effect(&deal_damage_to(Players::ControllerOf(that_card()), 1)),
    ])
    .card();
