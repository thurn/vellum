// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Aerie {1}{W}
//! Enchantment
//!
//! At the beginning of your end step, if you gained 3 or more life this turn, create a 2/2 white
//! Griffin creature token with flying.
// End of the generated card header.
// Phase draft 7cd13c225678: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Griffin Aerie
static GRIFFIN: CardDef = Token::GriffinToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GriffinAerie
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&create_tokens(you(), &GRIFFIN, 1)),
    ])
    .card()
    .creating(&[&GRIFFIN]);
