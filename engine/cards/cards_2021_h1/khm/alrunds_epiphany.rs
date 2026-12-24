// Generated from the card store by `just card header`: notes go below the end marker.
//! Alrund's Epiphany {5}{U}{U}
//! Sorcery
//!
//! Create two 1/1 blue Bird creature tokens with flying. Take an extra turn after this one. Exile
//! Alrund's Epiphany.
//! Foretell {4}{U}{U} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 597d8be82099, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alrund's Epiphany
static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AlrundsEpiphany
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &BIRD, 2),
            extra_turn(you()),
            exile(this()),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{4}{U}{U}"))])
    .card()
    .creating(&[&BIRD]);
