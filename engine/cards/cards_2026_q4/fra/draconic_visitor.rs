// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Visitor {3}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! If one or more artifact tokens would be created under your control, that many 5/5 red Dragon
//! creature tokens with flying are created instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Draconic Visitor
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DraconicVisitor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::creates_instead(
        Players::You,
        Types::ARTIFACT,
        &DRAGON,
    ))])
    .card()
    .creating(&[&DRAGON]);
