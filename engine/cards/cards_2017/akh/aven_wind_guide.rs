// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Wind Guide {2}{W}{U}
//! Creature — Bird Warrior, 2/3
//!
//! Flying, vigilance
//! Creature tokens you control have flying and vigilance.
//! Embalm {4}{W}{U} ({4}{W}{U}, Exile this card from your graveyard: Create a token that's a copy
//! of it, except it's a white Zombie Bird Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Phase draft c1ac9d58c954: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenWindGuide
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::embalm(mana("{4}{W}{U}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
