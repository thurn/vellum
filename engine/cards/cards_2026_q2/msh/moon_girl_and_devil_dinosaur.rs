// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon Girl and Devil Dinosaur {1}{G}{U}
//! Legendary Creature — Human Dinosaur Hero, 2/2
//!
//! Whenever you draw your second card each turn, until end of turn, Moon Girl and Devil Dinosaur's
//! base power and toughness become 6/6 and they gain trample.
//! Whenever an artifact you control enters, draw a card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MoonGirlAndDevilDinosaur
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
