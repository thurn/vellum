// Generated from the card store by `just card header`: notes go below the end marker.
//! Godo, Bandit Warlord {5}{R}
//! Legendary Creature — Human Barbarian, 3/3
//!
//! When Godo enters, you may search your library for an Equipment card, put it onto the
//! battlefield, then shuffle.
//! Whenever Godo attacks for the first time each turn, untap it and all Samurai you control. After
//! this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAMURAI: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Samurai),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GodoBanditWarlord
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Equipment),
                Found::OntoBattlefield,
            ),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .first_time_each_turn()
            .effect(&sequence(&[
                Effect::Untap(Objects::And(&Objects::This, &SAMURAI)),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
