// Generated from the card store by `just card header`: notes go below the end marker.
//! Stable Wormhole {2}{G}
//! Enchantment
//!
//! Whenever you attack, create a tapped Planet land token named New Planet with "{T}: Add one mana
//! of any color."
// End of the generated card header.
// Provisional (unread 89e35e443f21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stable Wormhole
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef =
    Printed::StableWormhole
        .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
            .effect(&create_tapped_tokens(you(), &NEW_PLANET, 1))])
        .card()
        .creating(&[&NEW_PLANET]);
