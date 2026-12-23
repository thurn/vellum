// Generated from the card store by `just card header`: notes go below the end marker.
//! Alela, Artful Provocateur {1}{W}{U}{B}
//! Legendary Creature — Faerie Warlock, 2/3
//!
//! Flying, deathtouch, lifelink
//! Other creatures you control with flying get +1/+0.
//! Whenever you cast an artifact or enchantment spell, create a 1/1 blue Faerie creature token with
//! flying.
// End of the generated card header.
// Phase draft 472f382298c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Alela, Artful Provocateur
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AlelaArtfulProvocateur
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&create_tokens(you(), &FAERIE, 1)),
    ])
    .card()
    .creating(&[&FAERIE]);
