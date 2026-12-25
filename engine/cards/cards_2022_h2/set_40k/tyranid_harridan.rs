// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyranid Harridan {4}{G}{U}
//! Creature — Tyranid, 4/4
//!
//! Flying, ward {4}
//! Shrieking Gargoyles — Whenever this creature or another Tyranid you control deals combat damage
//! to a player, create a 1/1 blue Tyranid Gargoyle creature token with flying.
// End of the generated card header.
// Provisional (unread be41de4bf0a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tyranid Harridan
use vellum_card::{Dealing, DealtTo, Subject};
static TYRANID_GARGOYLE: CardDef = Token::TyranidGargoyleToken
    .keywords(Keywords::FLYING)
    .card();

pub static CARD: CardDef = Printed::TyranidHarridan
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{4}"))),
        Ability::triggered(&Trigger::deals_damage(
            Subject::ThisOr(Filter::All(&[
                Filter::Subtype(Subtype::Tyranid),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_tokens(you(), &TYRANID_GARGOYLE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Shrieking Gargoyles")])
    .card()
    .creating(&[&TYRANID_GARGOYLE]);
