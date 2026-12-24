// Generated from the card store by `just card header`: notes go below the end marker.
//! Professional Face-Breaker {2}{R}
//! Creature — Human Warrior, 2/3
//!
//! Menace
//! Whenever one or more creatures you control deal combat damage to a player, create a Treasure
//! token.
//! Sacrifice a Treasure: Exile the top card of your library. You may play that card this turn.
// End of the generated card header.
// Provisional (unread a40ab4b7ad8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::ProfessionalFaceBreaker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Treasure,
        ))]))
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
