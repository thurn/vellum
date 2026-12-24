// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollenbright Wings {4}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Whenever enchanted creature deals combat damage to a player, create that many 1/1 green
//! Saproling creature tokens.
// End of the generated card header.
// Provisional (unread 509bfe9d34e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pollenbright Wings
use vellum_card::{Dealing, DealtTo, Subject};
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::PollenbrightWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::Carried,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SAPROLING]);
