// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Opulence {2}{R}
//! Creature — Vampire Noble, 3/1
//!
//! Whenever this creature or another nontoken Vampire you control dies, create a Treasure token.
//! (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! {R}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this
//! turn.
// End of the generated card header.
// Phase draft 7651a127a5ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ScionOfOpulence
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2)],
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
