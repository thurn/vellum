// Generated from the card store by `just card header`: notes go below the end marker.
//! Greensleeves, Maro-Sorcerer {3}{G}{G}
//! Legendary Creature — Elemental Sorcerer, */*
//!
//! Protection from planeswalkers and from Wizards
//! Greensleeves's power and toughness are each equal to the number of lands you control.
//! Landfall — Whenever a land you control enters, create a 3/3 green Badger creature token.
// End of the generated card header.
// Provisional (unread 577e1c0181d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Greensleeves, Maro-Sorcerer
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static BADGER: CardDef = Token::BadgerToken.card();

pub static CARD: CardDef = Printed::GreensleevesMaroSorcerer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::AddProtection(Protection::From(&Filter::Types(Types::PLANESWALKER))),
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Wizard))),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &BADGER, 1)),
    ])
    .card()
    .creating(&[&BADGER]);
