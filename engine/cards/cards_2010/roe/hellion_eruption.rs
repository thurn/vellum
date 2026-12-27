// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellion Eruption {5}{R}
//! Sorcery
//!
//! Sacrifice all creatures you control, then create that many 4/4 red Hellion creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HELLION: CardDef = Token::HellionToken.card();
pub static CARD: CardDef = Printed::HellionEruption
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice(permanents(creature_you_control())),
        create_tokens_arriving(you(), &HELLION, Amount::ThatMany, Arrival::NONE),
    ]))])
    .card()
    .creating(&[&HELLION]);
