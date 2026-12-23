// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-UK {3}{W}
//! Legendary Creature — Spider Human Hero, 3/4
//!
//! Web-slinging {2}{W} (You may cast this spell for {2}{W} if you also return a tapped creature you
//! control to its owner's hand.)
//! At the beginning of your end step, if two or more creatures entered the battlefield under your
//! control this turn, you draw a card and gain 2 life.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderUk
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{2}{W}"),
    )])
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, you()))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&sequence(&[draw(you(), 1), gain_life(you(), 2)]))])
    .card();
