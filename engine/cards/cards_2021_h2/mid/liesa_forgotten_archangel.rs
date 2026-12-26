// Generated from the card store by `just card header`: notes go below the end marker.
//! Liesa, Forgotten Archangel {2}{W}{W}{B}
//! Legendary Creature — Angel, 4/5
//!
//! Flying, lifelink
//! Whenever another nontoken creature you control dies, return that card to its owner's hand at the
//! beginning of the next end step.
//! If a creature an opponent controls would die, exile it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LiesaForgottenArchangel
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&delay_with(2, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::That(ReferenceNoun::Card)),
            (1, Reference::It),
        ]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
