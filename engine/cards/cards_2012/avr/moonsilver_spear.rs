// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonsilver Spear {4}
//! Artifact — Equipment
//!
//! Equipped creature has first strike.
//! Whenever equipped creature attacks, create a 4/4 white Angel creature token with flying.
//! Equip {4}
// End of the generated card header.
// Phase draft a0577f882935: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Moonsilver Spear
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MoonsilverSpear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&ANGEL]);
