// Generated from the card store by `just card header`: notes go below the end marker.
//! Fists of Ironwood {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, create two 1/1 green Saproling creature tokens.
//! Enchanted creature has trample.
// End of the generated card header.
// Provisional (unread ef9f5a2ddc16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fists of Ironwood
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FistsOfIronwood
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&create_tokens(you(), &SAPROLING, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card()
    .creating(&[&SAPROLING]);
