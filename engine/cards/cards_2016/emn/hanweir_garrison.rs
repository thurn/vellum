// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanweir Garrison {2}{R}
//! Creature — Human Soldier, 2/3
//!
//! Whenever this creature attacks, create two 1/1 red Human creature tokens that are tapped and
//! attacking.
//! (Melds with Hanweir Battlements.)
// End of the generated card header.
// Provisional (unread d8b4e9164cb1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hanweir Garrison
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::HanweirGarrison,
    PrintedShape::HanweirGarrison,
    &[
        Printed::HanweirGarrison.abilities(&[whenever_attacks(&create_attacking_tokens(
            you(),
            &HUMAN,
            2,
            each_opponent(),
        ))]),
    ],
)
.creating(&[&HUMAN]);
