// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes of Gitaxias {2}{U}
//! Sorcery
//!
//! Incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this
//! token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 66616eece343, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyesOfGitaxias
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))),
        draw(you(), 1),
    ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
