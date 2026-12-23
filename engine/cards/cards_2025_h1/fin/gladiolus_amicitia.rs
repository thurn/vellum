// Generated from the card store by `just card header`: notes go below the end marker.
//! Gladiolus Amicitia {4}{R}{G}
//! Legendary Creature — Human Warrior, 6/6
//!
//! When Gladiolus Amicitia enters, search your library for a land card, put it onto the battlefield
//! tapped, then shuffle.
//! Landfall — Whenever a land you control enters, another target creature you control gets +2/+2
//! and gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GladiolusAmicitia
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::Types(Types::LAND),
            Found::OntoBattlefieldTapped,
        )),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .target(&TargetSpec::permanent(creature_you_control()).other())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
