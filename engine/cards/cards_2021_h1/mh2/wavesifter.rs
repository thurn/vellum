// Generated from the card store by `just card header`: notes go below the end marker.
//! Wavesifter {3}{G}{U}
//! Creature — Elemental, 3/2
//!
//! Flying
//! When this creature enters, investigate twice. (To investigate, create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Evoke {G}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::Wavesifter
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::Keyword(&INVESTIGATE_TWICE)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{G}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&CLUE]);
