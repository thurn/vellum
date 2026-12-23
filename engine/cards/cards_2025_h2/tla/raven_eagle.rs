// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Eagle {2}{B}
//! Creature — Bird Assassin, 2/3
//!
//! Flying
//! Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a
//! creature card is exiled this way, create a Clue token. (It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
//! Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static EXILE: Effect = sequence(&[
    exile(target()),
    if_then(
        Condition::Is(Objects::Those, Filter::Types(Types::CREATURE)),
        &create_tokens(you(), &CLUE, 1),
    ),
]);

const CARD_IN_A_GRAVEYARD: TargetSpec =
    TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Any);

pub static CARD: CardDef = Printed::RavenEagle
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&EXILE).target(&CARD_IN_A_GRAVEYARD),
        whenever_attacks(&EXILE)
            .target(&CARD_IN_A_GRAVEYARD)
            .in_paragraph_before(),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&CLUE]);
