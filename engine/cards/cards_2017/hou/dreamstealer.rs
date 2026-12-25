// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamstealer {2}{B}
//! Creature — Human Wizard, 1/2
//!
//! Menace
//! Whenever this creature deals combat damage to a player, that player discards that many cards.
//! Eternalize {4}{B}{B} ({4}{B}{B}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread 60dfc8bf3dea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreamstealer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Discard {
            player: that_player(),
            count: Amount::Carried,
        }),
        Ability::eternalize(mana("{4}{B}{B}"), 0),
    ])
    .excepts(&[ETERNALIZED])
    .card();
