// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunspire Gatekeepers {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! When this creature enters, if you control two or more Gates, create a 2/2 white Knight creature
//! token with vigilance.
// End of the generated card header.
// Provisional (unread 77fc1d95103b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sunspire Gatekeepers
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SunspireGatekeepers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&create_tokens(you(), &KNIGHT, 1))])
    .card()
    .creating(&[&KNIGHT]);
