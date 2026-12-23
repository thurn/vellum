// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Girl, Legacy Hero {G}{W}
//! Legendary Creature — Spider Human Hero, 2/2
//!
//! During your turn, Spider-Girl has flying.
//! When Spider-Girl leaves the battlefield, create a 1/1 green and white Human Citizen creature
//! token.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Spider-Girl, Legacy Hero
static HUMAN_CITIZEN: CardDef = Token::HumanCitizenToken.card();

pub static CARD: CardDef = Printed::SpiderGirlLegacyHero
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(you())),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &HUMAN_CITIZEN, 1)),
    ])
    .card()
    .creating(&[&HUMAN_CITIZEN]);
