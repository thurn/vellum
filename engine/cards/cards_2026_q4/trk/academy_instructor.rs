// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Instructor {2}{R}
//! Creature — Bolian Officer, 0/3
//!
//! This creature gets +1/+0 for each Officer token you control.
//! Whenever you cast a noncreature spell, create a 1/1 red Officer creature token.
// End of the generated card header.
// Provisional (unread d2d0d181b3ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Academy Instructor
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef =
    Printed::AcademyInstructor
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Officer),
                        Filter::Whose(&Players::You),
                        Filter::Token,
                    ]))),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                )],
            }),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &OFFICER, 1)),
        ])
        .card()
        .creating(&[&OFFICER]);
