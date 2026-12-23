// Generated from the card store by `just card header`: notes go below the end marker.
//! Pegasus Refuge {3}{W}
//! Enchantment
//!
//! {2}, Discard a card: Create a 1/1 white Pegasus creature token with flying.
// End of the generated card header.
// Phase draft 3d3ad22c517c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Pegasus Refuge
static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PegasusRefuge
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard(Filter::Any)]))
            .effect(&create_tokens(you(), &PEGASUS, 1)),
    ])
    .card()
    .creating(&[&PEGASUS]);
