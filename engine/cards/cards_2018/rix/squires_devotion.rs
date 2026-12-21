// Generated from the card store by `just card header`: notes go below the end marker.
//! Squire's Devotion {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has lifelink.
//! When this Aura enters, create a 1/1 white Vampire creature token with lifelink.
// End of the generated card header.
// Phase draft b29655f60005: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Squire's Devotion
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::SquiresDevotion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        when_enters(&create_tokens(you(), &VAMPIRE, 1)),
    ])
    .card()
    .creating(&[&VAMPIRE]);
