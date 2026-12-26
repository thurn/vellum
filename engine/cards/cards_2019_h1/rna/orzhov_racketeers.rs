// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Racketeers {4}{B}
//! Creature — Human Rogue, 3/2
//!
//! Whenever this creature deals combat damage to a player, that player discards a card.
//! Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Orzhov Racketeers
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 2);

pub static CARD: CardDef = Printed::OrzhovRacketeers
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
        Ability::afterlife(&SPIRITS),
    ])
    .card()
    .creating(&[&SPIRIT]);
