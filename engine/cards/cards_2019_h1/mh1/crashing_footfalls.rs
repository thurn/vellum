// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Footfalls
//! Sorcery
//!
//! Suspend 4—{G} (Rather than cast this card from your hand, pay {G} and exile it with four time
//! counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! Create two 4/4 green Rhino creature tokens with trample.
// End of the generated card header.
// Provisional (unread 63e650c5a3cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Crashing Footfalls
static RHINO: CardDef = Token::RhinoToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::CrashingFootfalls
    .abilities(&[
        Ability::suspend(4, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&create_tokens(you(), &RHINO, 2)),
    ])
    .card()
    .creating(&[&RHINO]);
