// Generated from the card store by `just card header`: notes go below the end marker.
//! Glistening Dawn {2}{G}{G}
//! Sorcery
//!
//! Incubate X twice, where X is the number of lands you control. (To incubate X, create an
//! Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into
//! a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlisteningDawn
    .abilities(&[Ability::spell().where_x().effect(&do_times(
        &Amount::Fixed(2),
        &Effect::Keyword(&crate::tokens::incubate(Amount::Count(&permanents(
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        )))),
    ))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
