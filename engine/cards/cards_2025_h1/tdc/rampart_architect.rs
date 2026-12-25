// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampart Architect {3}{G}
//! Creature — Elephant Advisor, 3/4
//!
//! Whenever this creature enters or attacks, create a 1/3 white Wall creature token with defender.
//! Whenever a creature you control with defender dies, you may search your library for a basic land
//! card, put that card onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread fc6826ced941, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rampart Architect
static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &WALL, 1);
const TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::DEFENDER),
    ])),
);

pub static CARD: CardDef = Printed::RampartArchitect
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::triggered(&TRIGGER_2).effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card()
    .creating(&[&WALL]);
