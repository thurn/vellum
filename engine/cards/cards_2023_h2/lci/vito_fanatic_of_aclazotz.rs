// Generated from the card store by `just card header`: notes go below the end marker.
//! Vito, Fanatic of Aclazotz {2}{W}{B}
//! Legendary Creature — Vampire Demon, 4/4
//!
//! Flying
//! Whenever you sacrifice another permanent, you gain 2 life if this is the first time this ability
//! has resolved this turn. If it's the second time, each opponent loses 2 life. If it's the third
//! time, create a 4/3 white and black Vampire Demon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static VAMPIRE_DEMON: CardDef = Token::VampireDemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VitoFanaticOfAclazotz
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::sacrifices(
        Players::You,
        Subject::Another(Filter::Any),
    ))
    .effect(&sequence(&[
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(1),
            ),
            &gain_life(you(), 2),
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &lose_life(each_opponent(), 2),
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(3),
            ),
            &create_tokens(you(), &VAMPIRE_DEMON, 1),
        ),
    ]))])
    .card()
    .creating(&[&VAMPIRE_DEMON]);
