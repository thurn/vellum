// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, Jewel of Avishkar {2}{U}{R}
//! Legendary Creature — Human Artificer, 2/4
//!
//! Thopters you control have haste.
//! Whenever you cast a noncreature spell, create a 1/1 colorless Thopter artifact creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 46019416bcd8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saheeli, Jewel of Avishkar
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::SaheeliJewelOfAvishkar
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Thopter),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::HASTE)],
            }),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &THOPTER, 1)),
        ])
        .card()
        .creating(&[&THOPTER]);
