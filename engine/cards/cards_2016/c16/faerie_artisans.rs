// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Artisans {3}{U}
//! Creature — Faerie Artificer, 2/2
//!
//! Flying
//! Whenever a nontoken creature an opponent controls enters, create a token that's a copy of that
//! creature except it's an artifact in addition to its other types. Then exile all other tokens
//! created with this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        nontoken(),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::FaerieArtisans
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&THEIR_CREATURE_ENTERS).effect(&sequence(&[
            create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0)),
            // "Those" are the tokens just created now.
            exile(Objects::ExceptThose(&permanents(Filter::All(&[
                Filter::Token,
                Filter::CreatedWithThis,
            ])))),
        ])),
    ])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();
