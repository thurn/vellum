// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonblade Shinobi {3}{U}
//! Creature — Human Ninja, 3/2
//!
//! Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature
//! token with flying.
// End of the generated card header.
// Provisional (unread d418cf3c695f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Moonblade Shinobi
static ILLUSION: CardDef = Token::IllusionTokenU11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MoonbladeShinobi
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &ILLUSION,
            1,
        )),
    ])
    .card()
    .creating(&[&ILLUSION]);
