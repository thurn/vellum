// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonehoard Dracosaur {3}{R}{R}
//! Creature — Dinosaur Dragon, 5/5
//!
//! Flying, first strike
//! At the beginning of your upkeep, exile the top two cards of your library. You may play them this
//! turn. If you exiled a land card this way, create a 3/1 red Dinosaur creature token. If you
//! exiled a nonland card this way, create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static DINOSAUR: CardDef = Token::DinosaurTokenR.card();

const LAND_EXILED: Condition = exists(&Objects::Matching(
    &Objects::Those,
    Filter::Types(Types::LAND),
));
const NONLAND_EXILED: Condition = exists(&Objects::Matching(
    &Objects::Those,
    Filter::Not(&Filter::Types(Types::LAND)),
));

/// Both questions are asked before either token is made, while "those" are still the exiled
/// cards.
static UPKEEP: Effect = sequence(&[
    exile(top_of_library(&you(), 2)),
    permit_cast(
        you(),
        those(),
        Duration::EndOfTurn,
        CastTerms::PLAIN.played().worded_this_turn(),
    ),
    if_else(
        LAND_EXILED,
        &if_else(
            NONLAND_EXILED,
            &sequence(&[
                create_tokens(you(), &DINOSAUR, 1),
                create_tokens(you(), &TREASURE, 1),
            ]),
            &create_tokens(you(), &DINOSAUR, 1),
        ),
        &if_then(NONLAND_EXILED, &create_tokens(you(), &TREASURE, 1)),
    ),
]);

pub static CARD: CardDef = Printed::BonehoardDracosaur
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&UPKEEP),
    ])
    .card()
    .creating(&[&DINOSAUR, &TREASURE]);
