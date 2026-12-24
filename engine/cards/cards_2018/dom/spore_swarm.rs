// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Swarm {3}{G}
//! Instant
//!
//! Create three 1/1 green Saproling creature tokens.
// End of the generated card header.
// Provisional (unread 1d96fe8ec2a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spore Swarm
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SporeSwarm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SAPROLING, 3))])
    .card()
    .creating(&[&SAPROLING]);
