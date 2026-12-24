// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitive Puppet {1}
//! Artifact Creature — Construct, 0/2
//!
//! When this creature enters, scry 1.
//! Exile this creature: Create a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (unread 1f18c9681235, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Inquisitive Puppet
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::InquisitivePuppet
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Exile)]))
            .effect(&create_tokens(you(), &HUMAN, 1)),
    ])
    .card()
    .creating(&[&HUMAN]);
