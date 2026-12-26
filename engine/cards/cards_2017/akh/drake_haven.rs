// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Haven {2}{U}
//! Enchantment
//!
//! Whenever you cycle or discard a card, you may pay {1}. If you do, create a 2/2 blue Drake
//! creature token with flying.
// End of the generated card header.
// Provisional (unread 0712a18436cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drake Haven
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DrakeHaven
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &DRAKE, 1)),
        ])),
    ])
    .card()
    .creating(&[&DRAKE]);
