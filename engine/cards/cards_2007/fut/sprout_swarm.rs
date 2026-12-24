// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprout Swarm {1}{G}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 681547bd5d4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sprout Swarm
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SproutSwarm
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SAPROLING, 1))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card()
    .creating(&[&SAPROLING]);
