// Generated from the card store by `just card header`: notes go below the end marker.
//! Worf, Son of Mogh {1}{R}{W}
//! Legendary Creature — Klingon Warrior Officer, 3/3
//!
//! Menace
//! Other Officers you control get +1/+1.
//! Seek out — Whenever you draw your second card each turn, create a 1/1 red Officer creature
//! token.
// End of the generated card header.
// Provisional (unread c98d2523e5d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Worf, Son of Mogh
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef =
    Printed::WorfSonOfMogh
        .keywords(Keywords::MENACE)
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Officer),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &OFFICER, 1)),
        ])
        .flavor_words(&[FlavorWord::new(1, "Seek out")])
        .card()
        .creating(&[&OFFICER]);
