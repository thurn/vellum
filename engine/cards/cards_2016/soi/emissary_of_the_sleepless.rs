// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary of the Sleepless {4}{W}
//! Creature — Spirit, 2/4
//!
//! Flying
//! When this creature enters, if a creature died this turn, create a 1/1 white Spirit creature
//! token with flying.
// End of the generated card header.
// Provisional (unread eee445b0c7a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Emissary of the Sleepless
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EmissaryOfTheSleepless
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
