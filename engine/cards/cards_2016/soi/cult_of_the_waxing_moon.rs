// Generated from the card store by `just card header`: notes go below the end marker.
//! Cult of the Waxing Moon {4}{G}
//! Creature — Human Shaman, 5/4
//!
//! Whenever a permanent you control transforms into a non-Human creature, create a 2/2 green Wolf
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::CultOfTheWaxingMoon
    .abilities(&[
        Ability::triggered(&Trigger::transforms(vellum_card::Subject::A(Filter::All(
            &[
                yours(),
                Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Human))]),
            ],
        ))))
        .effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);
