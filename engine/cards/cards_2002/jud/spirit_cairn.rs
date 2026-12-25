// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Cairn {2}{W}
//! Enchantment
//!
//! Whenever a player discards a card, you may pay {W}. If you do, create a 1/1 white Spirit
//! creature token with flying.
// End of the generated card header.
// Provisional (unread 422a77ae43ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spirit Cairn
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SpiritCairn
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::EachPlayer)).effect(&sequence(&[
            may_pay(you(), mana("{W}")),
            if_then(if_you_do(), &create_tokens(you(), &SPIRIT, 1)),
        ])),
    ])
    .card()
    .creating(&[&SPIRIT]);
