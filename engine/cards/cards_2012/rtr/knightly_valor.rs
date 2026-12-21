// Generated from the card store by `just card header`: notes go below the end marker.
//! Knightly Valor {4}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, create a 2/2 white Knight creature token with vigilance. (Attacking
//! doesn't cause it to tap.)
//! Enchanted creature gets +2/+2 and has vigilance.
// End of the generated card header.
// Phase draft d9c309dc80ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Knightly Valor
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::KnightlyValor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&create_tokens(you(), &KNIGHT, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card()
    .creating(&[&KNIGHT]);
