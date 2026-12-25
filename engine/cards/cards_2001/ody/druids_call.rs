// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid's Call {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature is dealt damage, its controller creates that many 1/1 green Squirrel
//! creature tokens.
// End of the generated card header.
// Provisional (unread 4ef88691389e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Druid's Call
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::DruidsCall
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&create_tokens_arriving(
            controller_of(that_card()),
            &SQUIRREL,
            Amount::Carried,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);
