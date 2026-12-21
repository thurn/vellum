// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Swarm {3}{G}
//! Instant
//!
//! Create three 1/1 green Saproling creature tokens.
// End of the generated card header.
// Phase draft 1d96fe8ec2a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Spore Swarm
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SporeSwarm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SAPROLING, 3))])
    .card()
    .creating(&[&SAPROLING]);
