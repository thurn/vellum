// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex Witchstalker {4}{B}{B}
//! Creature — Wolf, 6/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters or dies, you gain 2 life.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 9da4c1635c6c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = gain_life(you(), 2);

pub static CARD: CardDef = Printed::ApexWitchstalker
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
