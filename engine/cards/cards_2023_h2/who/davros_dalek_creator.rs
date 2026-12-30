// Generated from the card store by `just card header`: notes go below the end marker.
//! Davros, Dalek Creator {1}{U}{B}{R}
//! Legendary Artifact Creature — Alien Scientist, 3/4
//!
//! Menace
//! At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace
//! if an opponent lost 3 or more life this turn. Then each opponent who lost 3 or more life this
//! turn faces a villainous choice — You draw a card, or that player discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DALEK: CardDef = Token::DalekToken.keywords(Keywords::MENACE).card();

/// The life that the player an instruction reads as "you" has lost this turn.
const LIFE_LOST: Amount = Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn);

pub static CARD: CardDef = Printed::DavrosDalekCreator
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Most(Players::EachOpponent, &LIFE_LOST),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &create_tokens(you(), &DALEK, 1),
            ),
            for_each_player(
                Players::Who(
                    &Players::EachOpponent,
                    &Condition::Compare(LIFE_LOST, Comparison::AtLeast, Amount::Fixed(3)),
                ),
                &villainous_choice(that_player(), &[draw(you(), 1), discard(that_player(), 1)]),
            ),
        ])),
    ])
    .card()
    .creating(&[&DALEK]);
