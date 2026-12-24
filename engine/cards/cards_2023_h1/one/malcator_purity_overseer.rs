// Generated from the card store by `just card header`: notes go below the end marker.
//! Malcator, Purity Overseer {1}{W}{U}
//! Legendary Creature — Phyrexian Elephant Wizard, 1/1
//!
//! When Malcator enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
//! At the beginning of your end step, if three or more artifacts entered the battlefield under your
//! control this turn, create a 3/3 colorless Phyrexian Golem artifact creature token.
// End of the generated card header.
// Provisional (unread 8fee199e2a60, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Malcator, Purity Overseer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::MalcatorPurityOverseer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
