// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph {6}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, put that card onto the
//! battlefield under your control at the beginning of the next end step. Sacrifice the creature
//! when you lose control of this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::Seraph
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&DAMAGED_CREATURE_DIES)
            .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                put_onto_battlefield(&onto_battlefield_under(carried_object(), you())),
                delay_with(2, those()),
            ]),
        ),
        Ability::triggered(&Trigger::NEXT_LOST).effect(&sacrifice(Objects::CarriedYouControl)),
    ])
    .card();
