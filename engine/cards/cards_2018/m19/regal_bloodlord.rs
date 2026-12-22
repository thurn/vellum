// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Bloodlord {3}{W}{B}
//! Creature — Vampire Soldier, 2/4
//!
//! Flying
//! At the beginning of each end step, if you gained life this turn, create a 1/1 black Bat creature
//! token with flying.
// End of the generated card header.
// Phase draft 5ee733a78c3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Regal Bloodlord
static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RegalBloodlord
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &BAT, 1)),
    ])
    .card()
    .creating(&[&BAT]);
