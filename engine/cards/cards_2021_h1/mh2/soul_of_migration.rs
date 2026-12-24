// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Migration {5}{W}{W}
//! Creature — Elemental, 2/4
//!
//! Flying
//! When this creature enters, create two 1/1 white Bird creature tokens with flying.
//! Evoke {3}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 76e54f3e7f8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Soul of Migration
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SoulOfMigration
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &BIRD, 2)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BIRD]);
