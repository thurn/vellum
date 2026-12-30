// Generated from the card store by `just card header`: notes go below the end marker.
//! Person of Interest {3}{R}
//! Creature — Human Rogue, 2/2
//!
//! When this creature enters, suspect it. Create a 2/2 white and blue Detective creature token. (A
//! suspected creature has menace and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DETECTIVE: CardDef = Token::DetectiveToken.card();

pub static CARD: CardDef = Printed::PersonOfInterest
    .abilities(&[when_enters(&sequence(&[
        Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
            this(),
        ))),
        create_tokens(you(), &DETECTIVE, 1),
    ]))])
    .card()
    .creating(&[&DETECTIVE]);
