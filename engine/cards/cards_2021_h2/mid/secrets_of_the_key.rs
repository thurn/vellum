// Generated from the card store by `just card header`: notes go below the end marker.
//! Secrets of the Key {U}
//! Instant
//!
//! Investigate. If this spell was cast from a graveyard, investigate twice instead. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Flashback {3}{U}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 1,
    token: &CLUE,
};

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};
pub static CARD: CardDef = Printed::SecretsOfTheKey
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &Effect::Keyword(&INVESTIGATE_TWICE),
        &Effect::Keyword(&INVESTIGATE),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&CLUE]);
