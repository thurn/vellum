// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Solidarity {W}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, create a 1/1 white Warrior creature token with vigilance.
//! Enchanted creature gets +1/+1 and has first strike. (It deals combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Phase draft 8fc844af052d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Cartouche of Solidarity
static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::CartoucheOfSolidarity
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&create_tokens(you(), &WARRIOR, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card()
    .creating(&[&WARRIOR]);
