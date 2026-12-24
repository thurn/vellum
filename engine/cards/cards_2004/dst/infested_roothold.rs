// Generated from the card store by `just card header`: notes go below the end marker.
//! Infested Roothold {4}{G}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Protection from artifacts
//! Whenever an opponent casts an artifact spell, you may create a 1/1 green Insect creature token.
// End of the generated card header.
// Phase draft 2bb36f59b57a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Infested Roothold
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::InfestedRoothold
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                SourceClass::Artifacts,
            ))],
        }),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &create_tokens(you(), &INSECT, 1))),
    ])
    .card()
    .creating(&[&INSECT]);
