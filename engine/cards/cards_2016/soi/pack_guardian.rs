// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack Guardian {2}{G}{G}
//! Creature — Wolf Spirit, 4/3
//!
//! Flash
//! When this creature enters, you may discard a land card. If you do, create a 2/2 green Wolf
//! creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::PackGuardian
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            cards_in(Zone::Hand, &you(), land()),
            Prompt::new(Purpose::Discard).most(1),
        ),
        discard_cards(those()),
        if_then(Condition::Did, &create_tokens(you(), &WOLF, 1)),
    ]))])
    .card()
    .creating(&[&WOLF]);
