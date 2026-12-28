// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, the Ascended {5}{W}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying
//! When Ob Nixilis enters, destroy all tapped creatures your opponents control. You gain 1 life for
//! each creature destroyed this way.
//! At the beginning of each end step, if you gained life this turn, create a 4/4 white Angel
//! creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ob Nixilis, the Ascended
static ANGEL: CardDef = Token::AngelTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ObNixilisTheAscended
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]))),
            Effect::GainLife {
                player: you(),
                amount: Amount::DestroyedThisWay,
            },
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
