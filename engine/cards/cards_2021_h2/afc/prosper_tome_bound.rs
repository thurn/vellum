// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosper, Tome-Bound {2}{B}{R}
//! Legendary Creature — Tiefling Warlock, 1/4
//!
//! Deathtouch
//! Mystic Arcanum — At the beginning of your end step, exile the top card of your library. Until
//! the end of your next turn, you may play that card.
//! Pact Boon — Whenever you play a card from exile, create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ProsperTomeBound
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::triggered(&Trigger::plays_card(
            Players::You,
            ZoneSet::EXILE,
            Filter::Any,
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[
        FlavorWord::new(0, "Mystic Arcanum"),
        FlavorWord::new(1, "Pact Boon"),
    ])
    .card()
    .creating(&[&TREASURE]);
