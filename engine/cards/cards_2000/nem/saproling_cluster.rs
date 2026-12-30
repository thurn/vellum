// Generated from the card store by `just card header`: notes go below the end marker.
//! Saproling Cluster {1}{G}
//! Enchantment
//!
//! {1}, Discard a card: Create a 1/1 green Saproling creature token. Any player may activate this
//! ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SaprolingCluster
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .any_player()
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
